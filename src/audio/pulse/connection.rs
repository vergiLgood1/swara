use std::io::BufReader;
use std::os::unix::net::UnixStream;
use std::time::Duration;

use pulseaudio::protocol::{
    self, AuthParams, AuthReply, Command, CommandReply, MAX_VERSION, MIN_VERSION, Prop, Props,
    ProtocolError, SetClientNameReply, SubscriptionEvent, SubscriptionMask,
};

use crate::audio::AudioError;

const IO_TIMEOUT: Duration = Duration::from_secs(2);

pub(super) struct PulseConnection {
    reader: BufReader<UnixStream>,
    protocol_version: u16,
    next_seq: u32,
}

impl PulseConnection {
    pub(super) fn connect_env() -> Result<Self, AudioError> {
        let path = pulseaudio::socket_path_from_env().ok_or_else(|| {
            AudioError::BackendUnavailable("PulseAudio socket not found".to_string())
        })?;
        let cookie = pulseaudio::cookie_path_from_env()
            .and_then(|path| std::fs::read(path).ok())
            .unwrap_or_default();
        let stream = UnixStream::connect(&path).map_err(|error| {
            AudioError::BackendUnavailable(format!(
                "failed to connect to {}: {error}",
                path.display()
            ))
        })?;
        Self::connect_stream(stream, &cookie)
            .map_err(|error| AudioError::BackendUnavailable(error.to_string()))
    }

    pub(super) fn connect_stream(stream: UnixStream, cookie: &[u8]) -> Result<Self, ProtocolError> {
        stream.set_read_timeout(Some(IO_TIMEOUT))?;
        stream.set_write_timeout(Some(IO_TIMEOUT))?;

        let mut connection = Self {
            reader: BufReader::new(stream),
            protocol_version: MAX_VERSION,
            next_seq: 0,
        };

        let auth_reply: AuthReply = connection.roundtrip(Command::Auth(AuthParams {
            version: MAX_VERSION,
            supports_shm: false,
            supports_memfd: false,
            cookie: cookie.to_vec(),
        }))?;
        let version = auth_reply.version.min(MAX_VERSION);
        if version < MIN_VERSION {
            return Err(ProtocolError::UnsupportedVersion(version));
        }
        connection.protocol_version = version;

        let mut props = Props::new();
        props.set(Prop::ApplicationName, c"Swara");
        let _: SetClientNameReply = connection.roundtrip(Command::SetClientName(props))?;

        Ok(connection)
    }

    pub(super) fn roundtrip<T: CommandReply>(
        &mut self,
        command: Command,
    ) -> Result<T, ProtocolError> {
        let seq = self.take_seq();
        protocol::write_command_message(
            self.reader.get_mut(),
            seq,
            &command,
            self.protocol_version,
        )?;
        let (reply_seq, reply) =
            protocol::read_reply_message::<T>(&mut self.reader, self.protocol_version)?;
        check_sequence(seq, reply_seq)?;
        Ok(reply)
    }

    pub(super) fn ack(&mut self, command: Command) -> Result<(), ProtocolError> {
        let seq = self.take_seq();
        protocol::write_command_message(
            self.reader.get_mut(),
            seq,
            &command,
            self.protocol_version,
        )?;
        let reply_seq = protocol::read_ack_message(&mut self.reader)?;
        check_sequence(seq, reply_seq)
    }

    pub(super) fn subscribe(&mut self, mask: SubscriptionMask) -> Result<(), ProtocolError> {
        self.ack(Command::Subscribe(mask))
    }

    pub(super) fn clear_io_timeouts(&mut self) -> Result<(), ProtocolError> {
        let stream = self.reader.get_mut();
        stream.set_read_timeout(None)?;
        stream.set_write_timeout(None)?;
        Ok(())
    }

    pub(super) fn try_clone_socket(&self) -> std::io::Result<UnixStream> {
        self.reader.get_ref().try_clone()
    }

    pub(super) fn read_subscription_event(&mut self) -> Result<SubscriptionEvent, ProtocolError> {
        match protocol::read_command_message(&mut self.reader, self.protocol_version)? {
            (_, Command::SubscribeEvent(event)) => Ok(event),
            (_, Command::Error(error)) => Err(ProtocolError::ServerError(error)),
            (_, command) => Err(ProtocolError::UnexpectedCommand(command.tag())),
        }
    }

    fn take_seq(&mut self) -> u32 {
        let seq = self.next_seq;
        self.next_seq = self.next_seq.wrapping_add(1);
        seq
    }
}

fn check_sequence(expected: u32, actual: u32) -> Result<(), ProtocolError> {
    if expected == actual {
        Ok(())
    } else {
        Err(ProtocolError::Invalid(format!(
            "unexpected sequence number: expected {expected}, got {actual}"
        )))
    }
}

#[cfg(test)]
mod tests {
    use std::ffi::CString;

    use pulseaudio::protocol::{
        Command, MAX_VERSION, ProtocolError, PulseError, ServerInfo, SinkInfo, SinkInfoList,
    };

    use super::PulseConnection;
    use crate::audio::pulse::test_support::{server_fixture, spawn_server};

    #[test]
    fn handshake_sends_auth_and_client_name() {
        let (client, server) = spawn_server(|_| {});

        let connection = PulseConnection::connect_stream(client, &[]).unwrap();

        assert_eq!(connection.protocol_version, MAX_VERSION);
        server.join().unwrap();
    }

    #[test]
    fn roundtrip_decodes_reply_and_checks_sequence() {
        let (client, server) = spawn_server(|server| {
            let (seq, command) = server.read_command().unwrap();
            assert_eq!(seq, 2);
            assert!(matches!(command, Command::GetServerInfo));
            server.reply(seq, &server_fixture());
        });
        let mut connection = PulseConnection::connect_stream(client, &[]).unwrap();

        let info: ServerInfo = connection.roundtrip(Command::GetServerInfo).unwrap();

        assert_eq!(
            info.default_sink_name,
            Some(CString::new("alsa_output.speakers").unwrap())
        );
        server.join().unwrap();
    }

    #[test]
    fn mismatched_sequence_is_rejected() {
        let (client, server) = spawn_server(|server| {
            let (seq, _) = server.read_command().unwrap();
            server.reply(seq + 1, &server_fixture());
        });
        let mut connection = PulseConnection::connect_stream(client, &[]).unwrap();

        let result: Result<ServerInfo, ProtocolError> =
            connection.roundtrip(Command::GetServerInfo);

        assert!(matches!(result, Err(ProtocolError::Invalid(_))));
        server.join().unwrap();
    }

    #[test]
    fn server_error_is_returned_as_protocol_error() {
        let (client, server) = spawn_server(|server| {
            let (seq, _) = server.read_command().unwrap();
            server.error(seq, PulseError::NoEntity);
        });
        let mut connection = PulseConnection::connect_stream(client, &[]).unwrap();

        let result: Result<SinkInfo, ProtocolError> =
            connection.roundtrip(Command::GetSinkInfoList);

        assert!(matches!(
            result,
            Err(ProtocolError::ServerError(PulseError::NoEntity))
        ));
        server.join().unwrap();
    }

    #[test]
    fn truncated_reply_is_an_io_error() {
        let (client, server) = spawn_server(|server| {
            let _ = server.read_command().unwrap();
        });
        let mut connection = PulseConnection::connect_stream(client, &[]).unwrap();

        let result: Result<ServerInfo, ProtocolError> =
            connection.roundtrip(Command::GetServerInfo);

        assert!(matches!(result, Err(ProtocolError::Io(_))));
        server.join().unwrap();
    }

    #[test]
    fn ack_validates_sequence() {
        let (client, server) = spawn_server(|server| {
            let (seq, command) = server.read_command().unwrap();
            assert!(matches!(command, Command::SetDefaultSink(_)));
            server.ack(seq);

            let (seq, command) = server.read_command().unwrap();
            assert!(matches!(command, Command::SetDefaultSink(_)));
            server.ack(seq + 1);
        });
        let mut connection = PulseConnection::connect_stream(client, &[]).unwrap();

        connection
            .ack(Command::SetDefaultSink(
                CString::new("alsa_output.speakers").unwrap(),
            ))
            .unwrap();
        let result = connection.ack(Command::SetDefaultSink(
            CString::new("alsa_output.speakers").unwrap(),
        ));

        assert!(matches!(result, Err(ProtocolError::Invalid(_))));
        server.join().unwrap();
    }

    #[test]
    fn server_error_from_ack_is_preserved() {
        let (client, server) = spawn_server(|server| {
            let (seq, _) = server.read_command().unwrap();
            server.error(seq, PulseError::NoEntity);
        });
        let mut connection = PulseConnection::connect_stream(client, &[]).unwrap();

        let result = connection.ack(Command::SetDefaultSink(CString::new("missing").unwrap()));

        assert!(matches!(
            result,
            Err(ProtocolError::ServerError(PulseError::NoEntity))
        ));
        server.join().unwrap();
    }

    fn _assert_sink_list_type(_: SinkInfoList) {}
}

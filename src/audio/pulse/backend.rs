use std::ffi::CString;
use std::sync::Mutex;

use pulseaudio::protocol::{
    CardInfo, Command, GetCardInfo, GetSinkInfo, GetSourceInfo, MoveStreamParams, ProtocolError,
    PulseError, SetCardProfileParams, SetDeviceMuteParams, SetDeviceVolumeParams,
    SetStreamMuteParams, SetStreamVolumeParams, SinkInfo, SinkInputInfo, SourceInfo,
};

use super::connection::PulseConnection;
use super::map;
use crate::audio::{
    AudioBackend, AudioCard, AudioDevice, AudioError, AudioStream, validate_channel_volumes,
    validate_volume,
};

type Connector = Box<dyn Fn() -> Result<PulseConnection, AudioError> + Send + Sync>;

enum CallError {
    Unavailable(String),
    Server(PulseError),
}

enum MoveResult {
    Moved,
    DeviceNotFound,
    StreamNotFound,
}

enum CardProfileResult {
    Set,
    CardNotFound,
    ProfileNotFound,
}

pub struct PulseBackend {
    connection: Mutex<Option<PulseConnection>>,
    connector: Connector,
}

impl PulseBackend {
    pub fn new() -> Self {
        Self::with_connector(Box::new(PulseConnection::connect_env))
    }

    fn with_connector(connector: Connector) -> Self {
        Self {
            connection: Mutex::new(None),
            connector,
        }
    }

    fn with_connection<T>(
        &self,
        action: impl FnOnce(&mut PulseConnection) -> Result<T, ProtocolError>,
    ) -> Result<T, CallError> {
        let mut connection = self
            .connection
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        if connection.is_none() {
            match (self.connector)() {
                Ok(new_connection) => *connection = Some(new_connection),
                Err(AudioError::BackendUnavailable(reason)) => {
                    return Err(CallError::Unavailable(reason));
                }
                Err(error) => return Err(CallError::Unavailable(error.to_string())),
            }
        }

        let active = connection
            .as_mut()
            .expect("connection was initialized above");
        match action(active) {
            Ok(value) => Ok(value),
            Err(ProtocolError::ServerError(error)) => Err(CallError::Server(error)),
            Err(error) => {
                *connection = None;
                Err(CallError::Unavailable(error.to_string()))
            }
        }
    }
}

impl Default for PulseBackend {
    fn default() -> Self {
        Self::new()
    }
}

impl AudioBackend for PulseBackend {
    fn name(&self) -> &'static str {
        "PulseAudio"
    }

    fn list_output_devices(&self) -> Result<Vec<AudioDevice>, AudioError> {
        self.with_connection(|connection| {
            let server = connection.roundtrip(Command::GetServerInfo)?;
            let sinks: Vec<SinkInfo> = connection.roundtrip(Command::GetSinkInfoList)?;
            let cards: Vec<CardInfo> = connection.roundtrip(Command::GetCardInfoList)?;
            Ok(map::outputs(&sinks, &server, &cards))
        })
        .map_err(list_error)
    }

    fn list_input_devices(&self) -> Result<Vec<AudioDevice>, AudioError> {
        self.with_connection(|connection| {
            let server = connection.roundtrip(Command::GetServerInfo)?;
            let sources: Vec<SourceInfo> = connection.roundtrip(Command::GetSourceInfoList)?;
            let cards: Vec<CardInfo> = connection.roundtrip(Command::GetCardInfoList)?;
            Ok(map::inputs(&sources, &server, &cards))
        })
        .map_err(list_error)
    }

    fn list_playback_streams(&self) -> Result<Vec<AudioStream>, AudioError> {
        self.with_connection(|connection| {
            let sinks: Vec<SinkInfo> = connection.roundtrip(Command::GetSinkInfoList)?;
            let inputs: Vec<SinkInputInfo> = connection.roundtrip(Command::GetSinkInputInfoList)?;
            Ok(map::streams(&inputs, &sinks))
        })
        .map_err(list_error)
    }

    fn list_cards(&self) -> Result<Vec<AudioCard>, AudioError> {
        self.with_connection(|connection| {
            let cards: Vec<CardInfo> = connection.roundtrip(Command::GetCardInfoList)?;
            Ok(map::cards(&cards))
        })
        .map_err(list_error)
    }

    fn set_device_volume(&self, device_id: &str, volume: f32) -> Result<(), AudioError> {
        validate_volume(volume)?;
        let name = device_name(device_id)?;
        let result = self.with_connection(|connection| match get_sink(connection, &name) {
            Ok(sink) => {
                let volume = map::uniform_channel_volume(volume, sink.sample_spec.channels);
                connection.ack(Command::SetSinkVolume(SetDeviceVolumeParams {
                    device_index: None,
                    device_name: Some(name.clone()),
                    volume,
                }))
            }
            Err(error) if is_no_entity(&error) => {
                let source = get_source(connection, &name)?;
                let volume = map::uniform_channel_volume(volume, source.sample_spec.channels);
                connection.ack(Command::SetSourceVolume(SetDeviceVolumeParams {
                    device_index: None,
                    device_name: Some(name.clone()),
                    volume,
                }))
            }
            Err(error) => Err(error),
        });
        result.map_err(|error| device_error(error, device_id))
    }

    fn set_device_channel_volumes(
        &self,
        device_id: &str,
        volumes: &[f32],
    ) -> Result<(), AudioError> {
        validate_channel_volumes(volumes)?;
        let name = device_name(device_id)?;
        let result = self.with_connection(|connection| match get_sink(connection, &name) {
            Ok(sink) => {
                let volume = map::per_channel_volume(volumes, sink.sample_spec.channels);
                connection.ack(Command::SetSinkVolume(SetDeviceVolumeParams {
                    device_index: None,
                    device_name: Some(name.clone()),
                    volume,
                }))
            }
            Err(error) if is_no_entity(&error) => {
                let source = get_source(connection, &name)?;
                let volume = map::per_channel_volume(volumes, source.sample_spec.channels);
                connection.ack(Command::SetSourceVolume(SetDeviceVolumeParams {
                    device_index: None,
                    device_name: Some(name.clone()),
                    volume,
                }))
            }
            Err(error) => Err(error),
        });
        result.map_err(|error| device_error(error, device_id))
    }

    fn set_device_mute(&self, device_id: &str, muted: bool) -> Result<(), AudioError> {
        let name = device_name(device_id)?;
        let result = self.with_connection(|connection| {
            match connection.ack(Command::SetSinkMute(SetDeviceMuteParams {
                device_index: None,
                device_name: Some(name.clone()),
                mute: muted,
            })) {
                Ok(()) => Ok(()),
                Err(error) if is_no_entity(&error) => {
                    connection.ack(Command::SetSourceMute(SetDeviceMuteParams {
                        device_index: None,
                        device_name: Some(name.clone()),
                        mute: muted,
                    }))
                }
                Err(error) => Err(error),
            }
        });
        result.map_err(|error| device_error(error, device_id))
    }

    fn set_default_device(&self, device_id: &str) -> Result<(), AudioError> {
        let name = device_name(device_id)?;
        let result = self.with_connection(|connection| {
            match connection.ack(Command::SetDefaultSink(name.clone())) {
                Ok(()) => Ok(()),
                Err(error) if is_no_entity(&error) => {
                    connection.ack(Command::SetDefaultSource(name.clone()))
                }
                Err(error) => Err(error),
            }
        });
        result.map_err(|error| device_error(error, device_id))
    }

    fn set_card_profile(&self, card_id: &str, profile_name: &str) -> Result<(), AudioError> {
        let card_name =
            CString::new(card_id).map_err(|_| AudioError::CardNotFound(card_id.to_owned()))?;
        let profile_name = CString::new(profile_name)
            .map_err(|_| AudioError::ProfileNotFound(profile_name.to_owned()))?;
        let result = self.with_connection(|connection| {
            let card: CardInfo = match connection.roundtrip(Command::GetCardInfo(GetCardInfo {
                index: None,
                name: Some(card_name.clone()),
            })) {
                Ok(card) => card,
                Err(error) if is_no_entity(&error) => {
                    return Ok(CardProfileResult::CardNotFound);
                }
                Err(error) => return Err(error),
            };
            if !card
                .profiles
                .iter()
                .any(|profile| profile.name.as_c_str() == profile_name.as_c_str())
            {
                return Ok(CardProfileResult::ProfileNotFound);
            }
            match connection.ack(Command::SetCardProfile(SetCardProfileParams {
                card_index: None,
                card_name: Some(card_name.clone()),
                profile_name: profile_name.clone(),
            })) {
                Ok(()) => Ok(CardProfileResult::Set),
                Err(error) if is_no_entity(&error) => Ok(CardProfileResult::ProfileNotFound),
                Err(error) => Err(error),
            }
        });
        match result {
            Ok(CardProfileResult::Set) => Ok(()),
            Ok(CardProfileResult::CardNotFound) => {
                Err(AudioError::CardNotFound(card_id.to_owned()))
            }
            Ok(CardProfileResult::ProfileNotFound) => Err(AudioError::ProfileNotFound(
                profile_name.to_string_lossy().into_owned(),
            )),
            Err(CallError::Unavailable(reason)) => Err(AudioError::BackendUnavailable(reason)),
            Err(CallError::Server(error)) => Err(AudioError::OperationFailed(error.to_string())),
        }
    }

    fn set_stream_volume(&self, stream_id: &str, volume: f32) -> Result<(), AudioError> {
        validate_volume(volume)?;
        let index = stream_index(stream_id)?;
        let result = self.with_connection(|connection| {
            let input: SinkInputInfo = connection.roundtrip(Command::GetSinkInputInfo(index))?;
            let volume = map::uniform_channel_volume(volume, input.sample_spec.channels);
            connection.ack(Command::SetSinkInputVolume(SetStreamVolumeParams {
                index,
                volume,
            }))
        });
        result.map_err(|error| stream_error(error, stream_id))
    }

    fn set_stream_mute(&self, stream_id: &str, muted: bool) -> Result<(), AudioError> {
        let index = stream_index(stream_id)?;
        let result = self.with_connection(|connection| {
            connection.ack(Command::SetSinkInputMute(SetStreamMuteParams {
                index,
                mute: muted,
            }))
        });
        result.map_err(|error| stream_error(error, stream_id))
    }

    fn move_stream(&self, stream_id: &str, device_id: &str) -> Result<(), AudioError> {
        let index = stream_index(stream_id)?;
        let name = device_name(device_id)?;
        let result = self.with_connection(|connection| match get_sink(connection, &name) {
            Ok(_) => match connection.ack(Command::MoveSinkInput(MoveStreamParams {
                index: Some(index),
                device_index: None,
                device_name: Some(name.clone()),
            })) {
                Ok(()) => Ok(MoveResult::Moved),
                Err(error) if is_no_entity(&error) => Ok(MoveResult::StreamNotFound),
                Err(error) => Err(error),
            },
            Err(error) if is_no_entity(&error) => Ok(MoveResult::DeviceNotFound),
            Err(error) => Err(error),
        });

        match result {
            Ok(MoveResult::Moved) => Ok(()),
            Ok(MoveResult::DeviceNotFound) => Err(AudioError::DeviceNotFound(device_id.to_owned())),
            Ok(MoveResult::StreamNotFound) => Err(AudioError::StreamNotFound(stream_id.to_owned())),
            Err(error) => Err(stream_error(error, stream_id)),
        }
    }
}

fn get_sink(connection: &mut PulseConnection, name: &CString) -> Result<SinkInfo, ProtocolError> {
    connection.roundtrip(Command::GetSinkInfo(GetSinkInfo {
        index: None,
        name: Some(name.clone()),
    }))
}

fn get_source(
    connection: &mut PulseConnection,
    name: &CString,
) -> Result<SourceInfo, ProtocolError> {
    connection.roundtrip(Command::GetSourceInfo(GetSourceInfo {
        index: None,
        name: Some(name.clone()),
    }))
}

fn is_no_entity(error: &ProtocolError) -> bool {
    matches!(error, ProtocolError::ServerError(PulseError::NoEntity))
}

fn device_name(device_id: &str) -> Result<CString, AudioError> {
    CString::new(device_id).map_err(|_| AudioError::DeviceNotFound(device_id.to_owned()))
}

fn stream_index(stream_id: &str) -> Result<u32, AudioError> {
    stream_id
        .parse::<u32>()
        .map_err(|_| AudioError::StreamNotFound(stream_id.to_owned()))
}

fn list_error(error: CallError) -> AudioError {
    match error {
        CallError::Unavailable(reason) => AudioError::BackendUnavailable(reason),
        CallError::Server(error) => AudioError::OperationFailed(error.to_string()),
    }
}

fn device_error(error: CallError, device_id: &str) -> AudioError {
    match error {
        CallError::Unavailable(reason) => AudioError::BackendUnavailable(reason),
        CallError::Server(PulseError::NoEntity) => AudioError::DeviceNotFound(device_id.to_owned()),
        CallError::Server(error) => AudioError::OperationFailed(error.to_string()),
    }
}

fn stream_error(error: CallError, stream_id: &str) -> AudioError {
    match error {
        CallError::Unavailable(reason) => AudioError::BackendUnavailable(reason),
        CallError::Server(PulseError::NoEntity) => AudioError::StreamNotFound(stream_id.to_owned()),
        CallError::Server(error) => AudioError::OperationFailed(error.to_string()),
    }
}

#[cfg(test)]
mod tests {
    use std::ffi::CString;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering};

    use pulseaudio::protocol::{
        CardInfo, CardProfileInfo, Command, MoveStreamParams, PulseError, SetCardProfileParams,
    };

    use super::PulseBackend;
    use crate::audio::pulse::connection::PulseConnection;
    use crate::audio::pulse::map;
    use crate::audio::pulse::test_support::{
        bare_stream_input_fixture, server_fixture, sink_fixture, source_fixture, spawn_server,
        stream_input_fixture,
    };
    use crate::audio::{AudioBackend, AudioError};

    fn backend_for(connection: PulseConnection) -> PulseBackend {
        let connection = std::sync::Mutex::new(Some(connection));
        PulseBackend::with_connector(Box::new(move || {
            connection
                .lock()
                .unwrap()
                .take()
                .ok_or_else(|| AudioError::BackendUnavailable("no test connection".into()))
        }))
    }

    fn offline_backend() -> PulseBackend {
        PulseBackend::with_connector(Box::new(|| {
            Err(AudioError::BackendUnavailable("offline".into()))
        }))
    }

    fn cstr(value: &str) -> CString {
        CString::new(value).unwrap()
    }

    #[test]
    fn lists_outputs_inputs_and_streams_from_fake_server() {
        let (client, server) = spawn_server(|server| {
            for _ in 0..8 {
                let (seq, command) = server.read_command().unwrap();
                match command {
                    Command::GetServerInfo => server.reply(seq, &server_fixture()),
                    Command::GetSinkInfoList => server.reply(seq, &vec![sink_fixture()]),
                    Command::GetSourceInfoList => {
                        server.reply(seq, &vec![source_fixture(false), source_fixture(true)])
                    }
                    Command::GetCardInfoList => server.reply(seq, &Vec::<CardInfo>::new()),
                    Command::GetSinkInputInfoList => {
                        server.reply(seq, &vec![stream_input_fixture()])
                    }
                    other => panic!("unexpected command: {other:?}"),
                }
            }
        });
        let backend = backend_for(PulseConnection::connect_stream(client, &[]).unwrap());

        let outputs = backend.list_output_devices().unwrap();
        let inputs = backend.list_input_devices().unwrap();
        let streams = backend.list_playback_streams().unwrap();

        assert_eq!(outputs[0].id, "alsa_output.speakers");
        assert_eq!(inputs.len(), 1);
        assert_eq!(inputs[0].id, "alsa_input.mic");
        assert_eq!(streams[0].id, "7");
        assert_eq!(streams[0].device_id, "alsa_output.speakers");
        server.join().unwrap();
    }

    #[test]
    fn sets_sink_volume_uniformly_for_all_channels() {
        let (client, server) = spawn_server(|server| {
            let (seq, command) = server.read_command().unwrap();
            assert!(matches!(command, Command::GetSinkInfo(_)));
            server.reply(seq, &sink_fixture());

            let (seq, command) = server.read_command().unwrap();
            match command {
                Command::SetSinkVolume(params) => {
                    assert_eq!(params.device_index, None);
                    assert_eq!(params.device_name, Some(cstr("alsa_output.speakers")));
                    assert_eq!(params.volume.channels().len(), 2);
                    assert!(
                        params
                            .volume
                            .channels()
                            .iter()
                            .all(|volume| (map::volume_fraction(*volume) - 0.4).abs() < 0.001)
                    );
                }
                other => panic!("unexpected command: {other:?}"),
            }
            server.ack(seq);
        });
        let backend = backend_for(PulseConnection::connect_stream(client, &[]).unwrap());

        backend
            .set_device_volume("alsa_output.speakers", 0.4)
            .unwrap();
        server.join().unwrap();
    }

    #[test]
    fn falls_back_to_source_for_volume_mute_and_default() {
        let device = cstr("alsa_input.mic");
        let (client, server) = spawn_server(move |server| {
            let (seq, command) = server.read_command().unwrap();
            assert!(matches!(command, Command::GetSinkInfo(_)));
            server.error(seq, PulseError::NoEntity);
            let (seq, command) = server.read_command().unwrap();
            assert!(matches!(command, Command::GetSourceInfo(_)));
            server.reply(seq, &source_fixture(false));
            let (seq, command) = server.read_command().unwrap();
            match command {
                Command::SetSourceVolume(params) => {
                    assert_eq!(params.device_name, Some(device.clone()));
                    assert_eq!(params.volume.channels().len(), 1);
                    assert!(
                        (map::volume_fraction(params.volume.channels()[0]) - 0.3).abs() < 0.001
                    );
                }
                other => panic!("unexpected command: {other:?}"),
            }
            server.ack(seq);

            let (seq, command) = server.read_command().unwrap();
            match command {
                Command::SetSinkMute(params) => {
                    assert_eq!(params.device_name, Some(device.clone()));
                    assert!(params.mute);
                }
                other => panic!("unexpected command: {other:?}"),
            }
            server.error(seq, PulseError::NoEntity);
            let (seq, command) = server.read_command().unwrap();
            match command {
                Command::SetSourceMute(params) => {
                    assert_eq!(params.device_name, Some(device.clone()));
                    assert!(params.mute);
                }
                other => panic!("unexpected command: {other:?}"),
            }
            server.ack(seq);

            let (seq, command) = server.read_command().unwrap();
            assert!(matches!(command, Command::SetDefaultSink(_)));
            server.error(seq, PulseError::NoEntity);
            let (seq, command) = server.read_command().unwrap();
            assert!(matches!(command, Command::SetDefaultSource(_)));
            server.ack(seq);
        });
        let backend = backend_for(PulseConnection::connect_stream(client, &[]).unwrap());

        backend.set_device_volume("alsa_input.mic", 0.3).unwrap();
        backend.set_device_mute("alsa_input.mic", true).unwrap();
        backend.set_default_device("alsa_input.mic").unwrap();
        server.join().unwrap();
    }

    #[test]
    fn sets_stream_volume_and_mute_by_index() {
        let (client, server) = spawn_server(|server| {
            let (seq, command) = server.read_command().unwrap();
            assert!(matches!(command, Command::GetSinkInputInfo(7)));
            server.reply(seq, &stream_input_fixture());

            let (seq, command) = server.read_command().unwrap();
            match command {
                Command::SetSinkInputVolume(params) => {
                    assert_eq!(params.index, 7);
                    assert_eq!(params.volume.channels().len(), 2);
                    assert!(
                        params
                            .volume
                            .channels()
                            .iter()
                            .all(|volume| (map::volume_fraction(*volume) - 0.75).abs() < 0.001)
                    );
                }
                other => panic!("unexpected command: {other:?}"),
            }
            server.ack(seq);

            let (seq, command) = server.read_command().unwrap();
            match command {
                Command::SetSinkInputMute(params) => {
                    assert_eq!(params.index, 7);
                    assert!(params.mute);
                }
                other => panic!("unexpected command: {other:?}"),
            }
            server.ack(seq);
        });
        let backend = backend_for(PulseConnection::connect_stream(client, &[]).unwrap());

        backend.set_stream_volume("7", 0.75).unwrap();
        backend.set_stream_mute("7", true).unwrap();
        server.join().unwrap();
    }

    #[test]
    fn moves_stream_after_verifying_destination() {
        let (client, server) = spawn_server(|server| {
            let (seq, command) = server.read_command().unwrap();
            match command {
                Command::GetSinkInfo(params) => {
                    assert_eq!(params.name, Some(cstr("alsa_output.headphones")));
                }
                other => panic!("unexpected command: {other:?}"),
            }
            server.reply(seq, &sink_fixture());

            let (seq, command) = server.read_command().unwrap();
            match command {
                Command::MoveSinkInput(MoveStreamParams {
                    index,
                    device_index,
                    device_name,
                }) => {
                    assert_eq!(index, Some(7));
                    assert_eq!(device_index, None);
                    assert_eq!(device_name, Some(cstr("alsa_output.headphones")));
                }
                other => panic!("unexpected command: {other:?}"),
            }
            server.ack(seq);
        });
        let backend = backend_for(PulseConnection::connect_stream(client, &[]).unwrap());

        backend.move_stream("7", "alsa_output.headphones").unwrap();
        server.join().unwrap();
    }

    #[test]
    fn maps_no_entity_to_domain_errors_and_keeps_connection() {
        let (client, server) = spawn_server(|server| {
            let (seq, _) = server.read_command().unwrap();
            server.error(seq, PulseError::NoEntity);
            let (seq, _) = server.read_command().unwrap();
            server.error(seq, PulseError::NoEntity);

            let (seq, command) = server.read_command().unwrap();
            assert!(matches!(command, Command::SetSinkInputMute(_)));
            server.error(seq, PulseError::NoEntity);

            let (seq, command) = server.read_command().unwrap();
            assert!(matches!(command, Command::GetServerInfo));
            server.reply(seq, &server_fixture());
            let (seq, command) = server.read_command().unwrap();
            assert!(matches!(command, Command::GetSinkInfoList));
            server.reply(seq, &vec![sink_fixture()]);
            let (seq, command) = server.read_command().unwrap();
            assert!(matches!(command, Command::GetCardInfoList));
            server.reply(seq, &Vec::<CardInfo>::new());
        });
        let backend = backend_for(PulseConnection::connect_stream(client, &[]).unwrap());

        assert_eq!(
            backend.set_device_volume("missing", 0.5),
            Err(AudioError::DeviceNotFound("missing".into()))
        );
        assert_eq!(
            backend.set_stream_mute("99", true),
            Err(AudioError::StreamNotFound("99".into()))
        );
        assert_eq!(backend.list_output_devices().unwrap().len(), 1);
        server.join().unwrap();
    }

    #[test]
    fn rejects_invalid_volume_without_touching_socket() {
        let calls = Arc::new(AtomicUsize::new(0));
        let connector_calls = Arc::clone(&calls);
        let backend = PulseBackend::with_connector(Box::new(move || {
            connector_calls.fetch_add(1, Ordering::SeqCst);
            Err(AudioError::BackendUnavailable("offline".into()))
        }));

        assert!(matches!(
            backend.set_device_volume("alsa_output.speakers", f32::NAN),
            Err(AudioError::InvalidVolume(value)) if value.is_nan()
        ));
        assert_eq!(
            backend.set_device_volume("alsa_output.speakers", 1.5),
            Err(AudioError::InvalidVolume(1.5))
        );
        assert_eq!(
            backend.set_stream_volume("7", 1.5),
            Err(AudioError::InvalidVolume(1.5))
        );
        assert_eq!(calls.load(Ordering::SeqCst), 0);
    }

    #[test]
    fn drops_connection_on_transport_failure_and_calls_connector_again() {
        let (client, server) = spawn_server(|server| {
            let _ = server.read_command().unwrap();
        });
        let calls = Arc::new(AtomicUsize::new(0));
        let connector_calls = Arc::clone(&calls);
        let connection =
            std::sync::Mutex::new(Some(PulseConnection::connect_stream(client, &[]).unwrap()));
        let backend =
            PulseBackend::with_connector(Box::new(move || {
                let attempt = connector_calls.fetch_add(1, Ordering::SeqCst);
                if attempt == 0 {
                    connection.lock().unwrap().take().ok_or_else(|| {
                        AudioError::BackendUnavailable("missing test connection".into())
                    })
                } else {
                    Err(AudioError::BackendUnavailable("offline".into()))
                }
            }));

        let first = backend.set_device_volume("alsa_output.speakers", 0.5);
        assert!(matches!(first, Err(AudioError::BackendUnavailable(_))));

        let second = backend.set_device_volume("alsa_output.speakers", 0.5);
        assert!(matches!(second, Err(AudioError::BackendUnavailable(_))));
        assert_eq!(calls.load(Ordering::SeqCst), 2);
        server.join().unwrap();
    }

    #[test]
    fn maps_other_server_errors_to_operation_failed() {
        let (client, server) = spawn_server(|server| {
            let (seq, _) = server.read_command().unwrap();
            server.error(seq, PulseError::AccessDenied);
        });
        let backend = backend_for(PulseConnection::connect_stream(client, &[]).unwrap());

        let result = backend.set_stream_mute("7", true);

        assert_eq!(
            result,
            Err(AudioError::OperationFailed("Access failure".into()))
        );
        server.join().unwrap();
    }

    #[test]
    fn rejects_unparseable_stream_id_before_connecting() {
        let backend = offline_backend();

        assert_eq!(
            backend.set_stream_mute("not-an-index", true),
            Err(AudioError::StreamNotFound("not-an-index".into()))
        );
        assert_eq!(
            backend.move_stream("7", "bad\0device"),
            Err(AudioError::DeviceNotFound("bad\0device".into()))
        );
    }

    #[test]
    fn sets_per_channel_sink_volumes() {
        let (client, server) = spawn_server(|server| {
            let (seq, command) = server.read_command().unwrap();
            assert!(matches!(command, Command::GetSinkInfo(_)));
            server.reply(seq, &sink_fixture());

            let (seq, command) = server.read_command().unwrap();
            match command {
                Command::SetSinkVolume(params) => {
                    assert_eq!(params.volume.channels().len(), 2);
                    assert!(
                        (map::volume_fraction(params.volume.channels()[0]) - 0.2).abs() < 0.001
                    );
                    assert!(
                        (map::volume_fraction(params.volume.channels()[1]) - 0.8).abs() < 0.001
                    );
                }
                other => panic!("unexpected command: {other:?}"),
            }
            server.ack(seq);
        });
        let backend = backend_for(PulseConnection::connect_stream(client, &[]).unwrap());

        backend
            .set_device_channel_volumes("alsa_output.speakers", &[0.2, 0.8])
            .unwrap();
        server.join().unwrap();
    }

    #[test]
    fn lists_cards_and_switches_profile() {
        let card = CardInfo {
            index: 5,
            name: cstr("bluez_card.41_42_BC_DC_A0_F6"),
            props: pulseaudio::protocol::Props::new(),
            owner_module_index: None,
            driver: None,
            ports: Vec::new(),
            profiles: vec![
                CardProfileInfo {
                    name: cstr("a2dp-sink"),
                    description: Some(cstr("A2DP Sink")),
                    available: 2,
                    num_sinks: 1,
                    num_sources: 0,
                    priority: 20,
                },
                CardProfileInfo {
                    name: cstr("headset-head-unit"),
                    description: Some(cstr("Headset")),
                    available: 2,
                    num_sinks: 1,
                    num_sources: 1,
                    priority: 10,
                },
            ],
            active_profile: Some(cstr("a2dp-sink")),
        };
        let fixture = card.clone();
        let (client, server) = spawn_server(move |server| {
            let (seq, command) = server.read_command().unwrap();
            assert!(matches!(command, Command::GetCardInfoList));
            server.reply(seq, &vec![fixture.clone()]);

            let (seq, command) = server.read_command().unwrap();
            assert!(matches!(command, Command::GetCardInfo(_)));
            server.reply(seq, &fixture);

            let (seq, command) = server.read_command().unwrap();
            match command {
                Command::SetCardProfile(SetCardProfileParams {
                    card_index,
                    card_name,
                    profile_name,
                }) => {
                    assert_eq!(card_index, None);
                    assert_eq!(card_name, Some(cstr("bluez_card.41_42_BC_DC_A0_F6")));
                    assert_eq!(profile_name, cstr("headset-head-unit"));
                }
                other => panic!("unexpected command: {other:?}"),
            }
            server.ack(seq);
        });
        let backend = backend_for(PulseConnection::connect_stream(client, &[]).unwrap());

        let cards = backend.list_cards().unwrap();
        assert_eq!(cards.len(), 1);
        assert!(cards[0].is_bluetooth());
        assert_eq!(cards[0].active_profile.as_deref(), Some("a2dp-sink"));

        backend
            .set_card_profile("bluez_card.41_42_BC_DC_A0_F6", "headset-head-unit")
            .unwrap();
        server.join().unwrap();
    }

    #[test]
    fn maps_missing_cards_and_profiles_to_domain_errors() {
        let card = CardInfo {
            index: 5,
            name: cstr("alsa_card.pci"),
            props: pulseaudio::protocol::Props::new(),
            owner_module_index: None,
            driver: None,
            ports: Vec::new(),
            profiles: vec![CardProfileInfo {
                name: cstr("output:analog-stereo"),
                description: None,
                available: 2,
                num_sinks: 1,
                num_sources: 0,
                priority: 0,
            }],
            active_profile: None,
        };
        let fixture = card.clone();
        let (client, server) = spawn_server(move |server| {
            let (seq, _) = server.read_command().unwrap();
            server.error(seq, PulseError::NoEntity);

            let (seq, command) = server.read_command().unwrap();
            assert!(matches!(command, Command::GetCardInfo(_)));
            server.reply(seq, &fixture);
        });
        let backend = backend_for(PulseConnection::connect_stream(client, &[]).unwrap());

        assert_eq!(
            backend.set_card_profile("missing-card", "off"),
            Err(AudioError::CardNotFound("missing-card".into()))
        );
        assert_eq!(
            backend.set_card_profile("alsa_card.pci", "missing-profile"),
            Err(AudioError::ProfileNotFound("missing-profile".into()))
        );
        server.join().unwrap();
    }

    #[test]
    fn enumerates_bare_and_unnamed_streams() {
        let (client, server) = spawn_server(|server| {
            let (seq, command) = server.read_command().unwrap();
            assert!(matches!(command, Command::GetSinkInfoList));
            server.reply(seq, &vec![sink_fixture()]);
            let (seq, command) = server.read_command().unwrap();
            assert!(matches!(command, Command::GetSinkInputInfoList));
            server.reply(seq, &vec![bare_stream_input_fixture()]);
        });
        let backend = backend_for(PulseConnection::connect_stream(client, &[]).unwrap());

        let streams = backend.list_playback_streams().unwrap();

        assert_eq!(streams[0].device_id, "3");
        server.join().unwrap();
    }
}

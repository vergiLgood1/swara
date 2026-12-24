use std::ffi::CString;
use std::io::BufReader;
use std::os::unix::net::UnixStream;
use std::thread::{self, JoinHandle};
use std::time::Duration;

use pulseaudio::protocol::{
    self, AuthReply, ChannelVolume, Command, CommandReply, MAX_VERSION, Prop, Props, ProtocolError,
    PulseError, ServerInfo, SetClientNameReply, SinkInfo, SinkInputInfo, SourceInfo, Volume,
};

use super::map::fraction_to_volume;

const TEST_TIMEOUT: Duration = Duration::from_secs(2);

pub(super) struct FakeServer {
    reader: BufReader<UnixStream>,
    version: u16,
}

impl FakeServer {
    fn new(stream: UnixStream) -> Self {
        stream.set_read_timeout(Some(TEST_TIMEOUT)).unwrap();
        stream.set_write_timeout(Some(TEST_TIMEOUT)).unwrap();
        Self {
            reader: BufReader::new(stream),
            version: MAX_VERSION,
        }
    }

    pub(super) fn read_command(&mut self) -> Result<(u32, Command), ProtocolError> {
        protocol::read_command_message(&mut self.reader, self.version)
    }

    pub(super) fn reply<T: CommandReply>(&mut self, seq: u32, reply: &T) {
        protocol::write_reply_message(self.reader.get_mut(), seq, reply, self.version).unwrap();
    }

    pub(super) fn ack(&mut self, seq: u32) {
        protocol::write_ack_message(self.reader.get_mut(), seq).unwrap();
    }

    pub(super) fn error(&mut self, seq: u32, error: PulseError) {
        protocol::write_error(self.reader.get_mut(), seq, &error).unwrap();
    }

    pub(super) fn event(&mut self, event: pulseaudio::protocol::SubscriptionEvent) {
        protocol::write_command_message(
            self.reader.get_mut(),
            u32::MAX,
            &Command::SubscribeEvent(event),
            self.version,
        )
        .unwrap();
    }

    pub(super) fn sleep(&mut self, duration: Duration) {
        thread::sleep(duration);
    }

    fn handshake(&mut self) {
        let (seq, command) = self.read_command().unwrap();
        assert_eq!(seq, 0);
        match command {
            Command::Auth(params) => {
                assert_eq!(params.version, MAX_VERSION);
                assert!(!params.supports_shm);
                assert!(!params.supports_memfd);
            }
            other => panic!("expected Auth command, got {other:?}"),
        }
        self.reply(
            seq,
            &AuthReply {
                version: MAX_VERSION,
                use_memfd: false,
                use_shm: false,
            },
        );

        let (seq, command) = self.read_command().unwrap();
        assert_eq!(seq, 1);
        match command {
            Command::SetClientName(props) => {
                assert_eq!(
                    prop_value(&props, Prop::ApplicationName).as_deref(),
                    Some("Swara")
                );
            }
            other => panic!("expected SetClientName command, got {other:?}"),
        }
        self.reply(seq, &SetClientNameReply { client_id: 1 });
    }
}

pub(super) fn spawn_server<F>(handler: F) -> (UnixStream, JoinHandle<()>)
where
    F: FnOnce(&mut FakeServer) + Send + 'static,
{
    let (client, server) = UnixStream::pair().unwrap();
    let handle = thread::spawn(move || {
        let mut fake = FakeServer::new(server);
        fake.handshake();
        handler(&mut fake);
    });
    (client, handle)
}

fn prop_value(props: &Props, prop: Prop) -> Option<String> {
    let raw = props.get(prop)?;
    let end = raw.iter().position(|&byte| byte == 0).unwrap_or(raw.len());
    Some(String::from_utf8_lossy(&raw[..end]).into_owned())
}

pub(super) fn cstr(value: &str) -> CString {
    CString::new(value).unwrap()
}

fn channel_volume(volume: f32, channels: u8) -> ChannelVolume {
    let volume = fraction_to_volume(volume);
    let mut cvolume = ChannelVolume::empty();
    for _ in 0..channels {
        cvolume.push(volume);
    }
    cvolume
}

pub(super) fn server_fixture() -> ServerInfo {
    ServerInfo {
        default_sink_name: Some(cstr("alsa_output.speakers")),
        default_source_name: Some(cstr("alsa_input.mic")),
        ..Default::default()
    }
}

pub(super) fn sink_fixture() -> SinkInfo {
    let mut cvolume = ChannelVolume::empty();
    cvolume.push(Volume::NORM);
    cvolume.push(Volume::MUTED);

    SinkInfo {
        index: 1,
        name: cstr("alsa_output.speakers"),
        description: Some(cstr("Speakers")),
        sample_spec: pulseaudio::protocol::SampleSpec {
            channels: 2,
            ..Default::default()
        },
        cvolume,
        ..Default::default()
    }
}

pub(super) fn source_fixture(monitor: bool) -> SourceInfo {
    if monitor {
        SourceInfo {
            index: 3,
            name: cstr("alsa_output.speakers.monitor"),
            description: Some(cstr("Monitor of Speakers")),
            monitor_of_sink_index: Some(1),
            monitor_of_sink_name: Some(cstr("alsa_output.speakers")),
            sample_spec: pulseaudio::protocol::SampleSpec {
                channels: 2,
                ..Default::default()
            },
            cvolume: channel_volume(0.8, 2),
            ..Default::default()
        }
    } else {
        SourceInfo {
            index: 2,
            name: cstr("alsa_input.mic"),
            description: Some(cstr("Microphone")),
            sample_spec: pulseaudio::protocol::SampleSpec {
                channels: 1,
                ..Default::default()
            },
            cvolume: channel_volume(0.6, 1),
            ..Default::default()
        }
    }
}

pub(super) fn stream_input_fixture() -> SinkInputInfo {
    let mut props = Props::new();
    props.set(Prop::ApplicationName, c"Firefox");
    props.set(Prop::ApplicationIconName, c"firefox");
    props.set(Prop::MediaName, c"YouTube");

    SinkInputInfo {
        index: 7,
        name: cstr("PlayStream"),
        sink_index: 1,
        sample_spec: pulseaudio::protocol::SampleSpec {
            channels: 2,
            ..Default::default()
        },
        cvolume: channel_volume(0.25, 2),
        props,
        corked: false,
        ..Default::default()
    }
}

pub(super) fn bare_stream_input_fixture() -> SinkInputInfo {
    SinkInputInfo {
        index: 8,
        name: cstr("PlayStream"),
        sink_index: 3,
        sample_spec: pulseaudio::protocol::SampleSpec {
            channels: 2,
            ..Default::default()
        },
        cvolume: channel_volume(0.5, 2),
        ..Default::default()
    }
}

pub(super) fn unnamed_stream_input_fixture() -> SinkInputInfo {
    SinkInputInfo {
        index: 9,
        name: cstr(""),
        sink_index: 0,
        sample_spec: pulseaudio::protocol::SampleSpec {
            channels: 1,
            ..Default::default()
        },
        cvolume: channel_volume(0.5, 1),
        ..Default::default()
    }
}

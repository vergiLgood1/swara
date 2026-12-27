use std::cell::RefCell;

use super::{
    AudioBackend, AudioCard, AudioDevice, AudioError, AudioStream, CardProfile, DeviceKind,
    average_volume, validate_channel_volumes, validate_volume,
};

struct MockState {
    outputs: Vec<AudioDevice>,
    inputs: Vec<AudioDevice>,
    streams: Vec<AudioStream>,
    cards: Vec<AudioCard>,
}

impl MockState {
    fn sample() -> Self {
        Self {
            outputs: vec![
                AudioDevice {
                    id: "output-speakers".into(),
                    name: "Speakers".into(),
                    description: "Built-in Analog Stereo".into(),
                    kind: DeviceKind::Output,
                    is_default: true,
                    muted: false,
                    volume: 0.65,
                    channel_volumes: vec![0.65, 0.65],
                    channels: 2,
                    card_id: Some("alsa_card.pci-0000_00_1f.3".into()),
                },
                AudioDevice {
                    id: "output-headphones".into(),
                    name: "Headphones".into(),
                    description: "USB Headset".into(),
                    kind: DeviceKind::Output,
                    is_default: false,
                    muted: false,
                    volume: 0.4,
                    channel_volumes: vec![0.4, 0.4],
                    channels: 2,
                    card_id: Some("bluez_card.41_42_BC_DC_A0_F6".into()),
                },
            ],
            inputs: vec![AudioDevice {
                id: "input-microphone".into(),
                name: "Microphone".into(),
                description: "Built-in Audio Analog Stereo".into(),
                kind: DeviceKind::Input,
                is_default: true,
                muted: false,
                volume: 0.8,
                channel_volumes: vec![0.8, 0.8],
                channels: 2,
                card_id: Some("alsa_card.pci-0000_00_1f.3".into()),
            }],
            streams: vec![
                AudioStream {
                    id: "stream-firefox".into(),
                    application_name: "Firefox".into(),
                    application_icon: Some("firefox".into()),
                    media_name: Some("YouTube".into()),
                    device_id: "output-speakers".into(),
                    volume: 0.5,
                    muted: false,
                },
                AudioStream {
                    id: "stream-spotify".into(),
                    application_name: "Spotify".into(),
                    application_icon: Some("spotify".into()),
                    media_name: Some("Focus Playlist".into()),
                    device_id: "output-headphones".into(),
                    volume: 0.7,
                    muted: false,
                },
            ],
            cards: vec![
                AudioCard {
                    id: "alsa_card.pci-0000_00_1f.3".into(),
                    name: "Built-in Audio".into(),
                    description: "alsa_card.pci-0000_00_1f.3".into(),
                    active_profile: Some("output:analog-stereo+input:analog-stereo".into()),
                    profiles: vec![
                        CardProfile {
                            name: "output:analog-stereo+input:analog-stereo".into(),
                            description: "Analog Stereo Duplex".into(),
                            available: true,
                            sinks: 1,
                            sources: 1,
                            priority: 6500,
                        },
                        CardProfile {
                            name: "output:hdmi-stereo".into(),
                            description: "Digital Stereo (HDMI)".into(),
                            available: true,
                            sinks: 1,
                            sources: 0,
                            priority: 5900,
                        },
                        CardProfile {
                            name: "off".into(),
                            description: "Off".into(),
                            available: true,
                            sinks: 0,
                            sources: 0,
                            priority: 0,
                        },
                    ],
                    is_bluetooth: false,
                    is_builtin: true,
                },
                AudioCard {
                    id: "bluez_card.41_42_BC_DC_A0_F6".into(),
                    name: "WH-1000XM5".into(),
                    description: "bluez_card.41_42_BC_DC_A0_F6".into(),
                    active_profile: Some("a2dp-sink".into()),
                    profiles: vec![
                        CardProfile {
                            name: "a2dp-sink".into(),
                            description: "High Fidelity Playback (A2DP Sink)".into(),
                            available: true,
                            sinks: 1,
                            sources: 0,
                            priority: 20,
                        },
                        CardProfile {
                            name: "headset-head-unit".into(),
                            description: "Headset Head Unit (HSP/HFP)".into(),
                            available: true,
                            sinks: 1,
                            sources: 1,
                            priority: 10,
                        },
                        CardProfile {
                            name: "off".into(),
                            description: "Off".into(),
                            available: true,
                            sinks: 0,
                            sources: 0,
                            priority: 0,
                        },
                    ],
                    is_bluetooth: true,
                    is_builtin: false,
                },
            ],
        }
    }

    fn device_mut(&mut self, device_id: &str) -> Result<&mut AudioDevice, AudioError> {
        self.outputs
            .iter_mut()
            .chain(self.inputs.iter_mut())
            .find(|device| device.id == device_id)
            .ok_or_else(|| AudioError::DeviceNotFound(device_id.to_owned()))
    }

    fn stream_mut(&mut self, stream_id: &str) -> Result<&mut AudioStream, AudioError> {
        self.streams
            .iter_mut()
            .find(|stream| stream.id == stream_id)
            .ok_or_else(|| AudioError::StreamNotFound(stream_id.to_owned()))
    }
}

pub struct MockBackend {
    state: RefCell<MockState>,
}

impl MockBackend {
    pub fn new() -> Self {
        Self {
            state: RefCell::new(MockState::sample()),
        }
    }
}

impl Default for MockBackend {
    fn default() -> Self {
        Self::new()
    }
}

impl AudioBackend for MockBackend {
    fn name(&self) -> &'static str {
        "Mock backend"
    }

    fn list_output_devices(&self) -> Result<Vec<AudioDevice>, AudioError> {
        Ok(self.state.borrow().outputs.clone())
    }

    fn list_input_devices(&self) -> Result<Vec<AudioDevice>, AudioError> {
        Ok(self.state.borrow().inputs.clone())
    }

    fn list_playback_streams(&self) -> Result<Vec<AudioStream>, AudioError> {
        Ok(self.state.borrow().streams.clone())
    }

    fn list_cards(&self) -> Result<Vec<AudioCard>, AudioError> {
        Ok(self.state.borrow().cards.clone())
    }

    fn set_device_volume(&self, device_id: &str, volume: f32) -> Result<(), AudioError> {
        validate_volume(volume)?;
        let mut state = self.state.borrow_mut();
        let device = state.device_mut(device_id)?;
        device.volume = volume;
        device.channel_volumes = vec![volume; device.channels.max(1) as usize];
        Ok(())
    }

    fn set_device_channel_volumes(
        &self,
        device_id: &str,
        volumes: &[f32],
    ) -> Result<(), AudioError> {
        validate_channel_volumes(volumes)?;
        let mut state = self.state.borrow_mut();
        let device = state.device_mut(device_id)?;
        device.channel_volumes = fit_channel_volumes(volumes, device.channels);
        device.volume = average_volume(&device.channel_volumes);
        Ok(())
    }

    fn set_device_mute(&self, device_id: &str, muted: bool) -> Result<(), AudioError> {
        let mut state = self.state.borrow_mut();
        state.device_mut(device_id)?.muted = muted;
        Ok(())
    }

    fn set_default_device(&self, device_id: &str) -> Result<(), AudioError> {
        let mut state = self.state.borrow_mut();
        let kind = state.device_mut(device_id)?.kind;
        let devices = match kind {
            DeviceKind::Output => &mut state.outputs,
            DeviceKind::Input => &mut state.inputs,
        };
        for device in devices {
            device.is_default = device.id == device_id;
        }
        Ok(())
    }

    fn set_card_profile(&self, card_id: &str, profile_name: &str) -> Result<(), AudioError> {
        let mut state = self.state.borrow_mut();
        let card = state
            .cards
            .iter_mut()
            .find(|card| card.id == card_id)
            .ok_or_else(|| AudioError::CardNotFound(card_id.to_owned()))?;
        if !card
            .profiles
            .iter()
            .any(|profile| profile.name == profile_name)
        {
            return Err(AudioError::ProfileNotFound(profile_name.to_owned()));
        }
        card.active_profile = Some(profile_name.to_owned());
        Ok(())
    }

    fn set_stream_volume(&self, stream_id: &str, volume: f32) -> Result<(), AudioError> {
        validate_volume(volume)?;
        let mut state = self.state.borrow_mut();
        state.stream_mut(stream_id)?.volume = volume;
        Ok(())
    }

    fn set_stream_mute(&self, stream_id: &str, muted: bool) -> Result<(), AudioError> {
        let mut state = self.state.borrow_mut();
        state.stream_mut(stream_id)?.muted = muted;
        Ok(())
    }

    fn move_stream(&self, stream_id: &str, device_id: &str) -> Result<(), AudioError> {
        let mut state = self.state.borrow_mut();
        if !state.outputs.iter().any(|device| device.id == device_id) {
            return Err(AudioError::DeviceNotFound(device_id.to_owned()));
        }
        state.stream_mut(stream_id)?.device_id = device_id.to_owned();
        Ok(())
    }
}

fn fit_channel_volumes(volumes: &[f32], channels: u8) -> Vec<f32> {
    let count = channels.max(1) as usize;
    (0..count)
        .map(|index| {
            volumes
                .get(index)
                .or_else(|| volumes.last())
                .copied()
                .unwrap_or(0.0)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::MockBackend;
    use crate::audio::{AudioBackend, AudioError};

    #[test]
    fn sample_state_contains_devices_and_streams() {
        let backend = MockBackend::new();

        let outputs = backend.list_output_devices().unwrap();
        assert_eq!(outputs.len(), 2);
        assert!(outputs[0].is_default);

        let inputs = backend.list_input_devices().unwrap();
        assert_eq!(inputs.len(), 1);
        assert!(inputs[0].is_default);

        let streams = backend.list_playback_streams().unwrap();
        assert_eq!(streams.len(), 2);
    }

    #[test]
    fn updates_device_volume_and_mute() {
        let backend = MockBackend::new();

        backend.set_device_volume("output-speakers", 0.25).unwrap();
        backend.set_device_mute("output-speakers", true).unwrap();
        backend.set_device_volume("input-microphone", 0.15).unwrap();

        let outputs = backend.list_output_devices().unwrap();
        assert_eq!(outputs[0].volume, 0.25);
        assert!(outputs[0].muted);

        let inputs = backend.list_input_devices().unwrap();
        assert_eq!(inputs[0].volume, 0.15);
    }

    #[test]
    fn rejects_invalid_device_volume() {
        let backend = MockBackend::new();

        assert_eq!(
            backend.set_device_volume("output-speakers", 2.0),
            Err(AudioError::InvalidVolume(2.0))
        );
        assert_eq!(
            backend.set_device_volume("missing", 0.5),
            Err(AudioError::DeviceNotFound("missing".into()))
        );

        let outputs = backend.list_output_devices().unwrap();
        assert_eq!(outputs[0].volume, 0.65);
    }

    #[test]
    fn switches_default_output_device_only() {
        let backend = MockBackend::new();

        backend.set_default_device("output-headphones").unwrap();

        let outputs = backend.list_output_devices().unwrap();
        assert!(!outputs[0].is_default);
        assert!(outputs[1].is_default);

        let inputs = backend.list_input_devices().unwrap();
        assert!(inputs[0].is_default);
    }

    #[test]
    fn switches_default_input_device_only() {
        let backend = MockBackend::new();

        backend.set_default_device("input-microphone").unwrap();

        let outputs = backend.list_output_devices().unwrap();
        assert!(outputs[0].is_default);
    }

    #[test]
    fn unknown_device_operations_fail() {
        let backend = MockBackend::new();

        assert_eq!(
            backend.set_device_mute("missing", true),
            Err(AudioError::DeviceNotFound("missing".into()))
        );
        assert_eq!(
            backend.set_default_device("missing"),
            Err(AudioError::DeviceNotFound("missing".into()))
        );
    }

    #[test]
    fn updates_stream_volume_and_mute() {
        let backend = MockBackend::new();

        backend.set_stream_volume("stream-firefox", 0.9).unwrap();
        backend.set_stream_mute("stream-firefox", true).unwrap();

        let streams = backend.list_playback_streams().unwrap();
        let firefox = streams
            .iter()
            .find(|stream| stream.id == "stream-firefox")
            .unwrap();
        assert_eq!(firefox.volume, 0.9);
        assert!(firefox.muted);
    }

    #[test]
    fn rejects_invalid_stream_operations() {
        let backend = MockBackend::new();

        assert_eq!(
            backend.set_stream_volume("stream-firefox", -1.0),
            Err(AudioError::InvalidVolume(-1.0))
        );
        assert_eq!(
            backend.set_stream_mute("missing", true),
            Err(AudioError::StreamNotFound("missing".into()))
        );
    }

    #[test]
    fn moves_stream_to_output_device() {
        let backend = MockBackend::new();

        backend
            .move_stream("stream-firefox", "output-headphones")
            .unwrap();

        let streams = backend.list_playback_streams().unwrap();
        assert_eq!(streams[0].device_id, "output-headphones");
    }

    #[test]
    fn updates_channel_volumes_and_card_profiles() {
        let backend = MockBackend::new();

        backend
            .set_device_channel_volumes("output-speakers", &[0.2, 0.8])
            .unwrap();
        let outputs = backend.list_output_devices().unwrap();
        assert_eq!(outputs[0].channel_volumes, vec![0.2, 0.8]);
        assert!((outputs[0].volume - 0.5).abs() < 0.001);

        backend
            .set_card_profile("bluez_card.41_42_BC_DC_A0_F6", "headset-head-unit")
            .unwrap();
        let cards = backend.list_cards().unwrap();
        assert_eq!(
            cards[1].active_profile.as_deref(),
            Some("headset-head-unit")
        );
        assert_eq!(
            backend.set_card_profile("missing", "off"),
            Err(AudioError::CardNotFound("missing".into()))
        );
        assert_eq!(
            backend.set_card_profile("bluez_card.41_42_BC_DC_A0_F6", "missing"),
            Err(AudioError::ProfileNotFound("missing".into()))
        );
    }

    #[test]
    fn rejects_moving_stream_to_invalid_target() {
        let backend = MockBackend::new();

        assert_eq!(
            backend.move_stream("missing", "output-headphones"),
            Err(AudioError::StreamNotFound("missing".into()))
        );
        assert_eq!(
            backend.move_stream("stream-firefox", "input-microphone"),
            Err(AudioError::DeviceNotFound("input-microphone".into()))
        );

        let streams = backend.list_playback_streams().unwrap();
        assert_eq!(streams[0].device_id, "output-speakers");
    }
}

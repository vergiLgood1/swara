use serde::{Deserialize, Serialize};

use super::AudioError;

pub const MIN_VOLUME: f32 = 0.0;
pub const MAX_VOLUME: f32 = 1.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DeviceKind {
    Output,
    Input,
}

#[derive(Debug, Clone, PartialEq)]
pub struct AudioDevice {
    pub id: String,
    pub name: String,
    pub description: String,
    pub kind: DeviceKind,
    pub is_default: bool,
    pub muted: bool,
    pub volume: f32,
    pub channel_volumes: Vec<f32>,
    pub channels: u8,
    pub card_id: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct AudioStream {
    pub id: String,
    pub application_name: String,
    pub application_icon: Option<String>,
    pub media_name: Option<String>,
    pub device_id: String,
    pub volume: f32,
    pub muted: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CardProfile {
    pub name: String,
    pub description: String,
    pub available: bool,
    pub sinks: u32,
    pub sources: u32,
    pub priority: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AudioCard {
    pub id: String,
    pub name: String,
    pub description: String,
    pub active_profile: Option<String>,
    pub profiles: Vec<CardProfile>,
    pub is_bluetooth: bool,
    pub is_builtin: bool,
}

impl AudioCard {
    pub fn is_bluetooth(&self) -> bool {
        self.is_bluetooth
    }

    pub fn is_builtin(&self) -> bool {
        self.is_builtin
    }

    pub fn available_profiles(&self) -> impl Iterator<Item = &CardProfile> {
        self.profiles.iter().filter(|profile| profile.available)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BuiltinDeviceTarget {
    pub card_id: String,
    pub profile: Option<String>,
    pub output_id: Option<String>,
    pub input_id: Option<String>,
}

pub fn builtin_device_target(
    outputs: &[AudioDevice],
    inputs: &[AudioDevice],
    cards: &[AudioCard],
) -> Option<BuiltinDeviceTarget> {
    let card = cards
        .iter()
        .filter(|card| card.is_builtin())
        .max_by_key(|card| builtin_card_rank(card, outputs, inputs))?;
    let output = preferred_builtin_device(outputs, &card.id);
    let input = preferred_builtin_device(inputs, &card.id);
    let profile = if output.is_none() || input.is_none() {
        preferred_builtin_profile(card).map(|profile| profile.name.clone())
    } else {
        None
    };
    if profile.is_none() && output.is_none() && input.is_none() {
        return None;
    }

    Some(BuiltinDeviceTarget {
        card_id: card.id.clone(),
        profile,
        output_id: output.map(|device| device.id.clone()),
        input_id: input.map(|device| device.id.clone()),
    })
}

fn builtin_card_rank(card: &AudioCard, outputs: &[AudioDevice], inputs: &[AudioDevice]) -> u8 {
    let has_analog_profile = card
        .available_profiles()
        .any(|profile| profile.name.contains("analog"));
    let has_analog_device = outputs.iter().chain(inputs.iter()).any(|device| {
        device.card_id.as_deref() == Some(&card.id) && builtin_device_rank(device).is_some()
    });
    u8::from(has_analog_profile || has_analog_device)
}

fn preferred_builtin_device<'a>(
    devices: &'a [AudioDevice],
    card_id: &str,
) -> Option<&'a AudioDevice> {
    devices
        .iter()
        .filter(|device| device.card_id.as_deref() == Some(card_id))
        .filter_map(|device| builtin_device_rank(device).map(|rank| (rank, device)))
        .max_by_key(|(rank, _)| *rank)
        .map(|(_, device)| device)
}

fn builtin_device_rank(device: &AudioDevice) -> Option<u8> {
    if device.id.contains("analog-stereo") {
        Some(2)
    } else if device.id.contains("analog") {
        Some(1)
    } else {
        None
    }
}

fn preferred_builtin_profile(card: &AudioCard) -> Option<&CardProfile> {
    let available = || card.available_profiles();
    let analog = |profile: &&CardProfile| profile.name.contains("analog");

    available()
        .filter(|profile| analog(profile) && profile.sinks > 0 && profile.sources > 0)
        .max_by_key(|profile| profile.priority)
        .or_else(|| {
            available()
                .filter(|profile| analog(profile) && profile.sinks > 0)
                .max_by_key(|profile| profile.priority)
        })
        .or_else(|| {
            available()
                .filter(|profile| analog(profile) && profile.sources > 0)
                .max_by_key(|profile| profile.priority)
        })
}

#[derive(Debug, Clone, PartialEq)]
pub struct AudioSnapshot {
    pub outputs: Vec<AudioDevice>,
    pub inputs: Vec<AudioDevice>,
    pub streams: Vec<AudioStream>,
    pub cards: Vec<AudioCard>,
}

pub fn validate_volume(volume: f32) -> Result<(), AudioError> {
    if volume.is_finite() && (MIN_VOLUME..=MAX_VOLUME).contains(&volume) {
        Ok(())
    } else {
        Err(AudioError::InvalidVolume(volume))
    }
}

pub fn validate_channel_volumes(volumes: &[f32]) -> Result<(), AudioError> {
    if volumes.is_empty() {
        return Err(AudioError::InvalidVolume(f32::NAN));
    }
    for volume in volumes {
        validate_volume(*volume)?;
    }
    Ok(())
}

pub fn average_volume(volumes: &[f32]) -> f32 {
    if volumes.is_empty() {
        return 0.0;
    }
    let sum: f32 = volumes.iter().copied().sum();
    let average = sum / volumes.len() as f32;
    if average.is_finite() {
        average.clamp(MIN_VOLUME, MAX_VOLUME)
    } else {
        0.0
    }
}

#[cfg(test)]
mod tests {
    use super::{
        AudioCard, AudioDevice, BuiltinDeviceTarget, CardProfile, DeviceKind, MAX_VOLUME,
        MIN_VOLUME, average_volume, builtin_device_target, validate_channel_volumes,
        validate_volume,
    };
    use crate::audio::AudioError;

    fn device(id: &str, kind: DeviceKind, card_id: &str) -> AudioDevice {
        AudioDevice {
            id: id.into(),
            name: id.into(),
            description: id.into(),
            kind,
            is_default: false,
            muted: false,
            volume: 0.5,
            channel_volumes: vec![0.5],
            channels: 2,
            card_id: Some(card_id.into()),
        }
    }

    fn profile(name: &str, available: bool, priority: u32) -> CardProfile {
        CardProfile {
            name: name.into(),
            description: name.into(),
            available,
            sinks: 1,
            sources: 1,
            priority,
        }
    }

    #[test]
    fn accepts_volume_at_bounds() {
        assert_eq!(validate_volume(MIN_VOLUME), Ok(()));
        assert_eq!(validate_volume(MAX_VOLUME), Ok(()));
        assert_eq!(validate_volume(0.5), Ok(()));
    }

    #[test]
    fn rejects_volume_outside_range() {
        assert_eq!(
            validate_volume(-0.01),
            Err(AudioError::InvalidVolume(-0.01))
        );
        assert_eq!(validate_volume(1.01), Err(AudioError::InvalidVolume(1.01)));
    }

    #[test]
    fn rejects_non_finite_volume() {
        assert!(matches!(
            validate_volume(f32::NAN),
            Err(AudioError::InvalidVolume(value)) if value.is_nan()
        ));
        assert_eq!(
            validate_volume(f32::INFINITY),
            Err(AudioError::InvalidVolume(f32::INFINITY))
        );
    }

    #[test]
    fn validates_channel_volumes() {
        assert_eq!(validate_channel_volumes(&[0.25, 0.75]), Ok(()));
        assert!(validate_channel_volumes(&[]).is_err());
        assert_eq!(
            validate_channel_volumes(&[0.5, 1.5]),
            Err(AudioError::InvalidVolume(1.5))
        );
    }

    #[test]
    fn averages_channel_volumes() {
        assert_eq!(average_volume(&[0.2, 0.8]), 0.5);
        assert_eq!(average_volume(&[]), 0.0);
    }

    #[test]
    fn available_profiles_hide_unavailable_entries() {
        let card = AudioCard {
            id: "alsa_card.pci-0000_00_1f.3".into(),
            name: "Built-in Audio".into(),
            description: "alsa_card.pci-0000_00_1f.3".into(),
            active_profile: Some("output:hdmi-stereo".into()),
            profiles: vec![
                profile("output:hdmi-stereo", false, 5900),
                profile("output:analog-stereo+input:analog-stereo", true, 6565),
            ],
            is_bluetooth: false,
            is_builtin: true,
        };

        let names = card
            .available_profiles()
            .map(|profile| profile.name.as_str())
            .collect::<Vec<_>>();
        assert_eq!(names, vec!["output:analog-stereo+input:analog-stereo"]);
    }

    #[test]
    fn reset_target_switches_builtin_card_to_analog_duplex() {
        let card_id = "alsa_card.pci-0000_00_1f.3";
        let cards = vec![AudioCard {
            id: card_id.into(),
            name: "Built-in Audio".into(),
            description: card_id.into(),
            active_profile: Some("output:hdmi-stereo+input:analog-stereo".into()),
            profiles: vec![
                profile("output:analog-stereo+input:analog-stereo", true, 6565),
                profile("output:hdmi-stereo+input:analog-stereo", false, 5965),
            ],
            is_bluetooth: false,
            is_builtin: true,
        }];
        let outputs = vec![
            device(
                "alsa_output.pci-0000_00_1f.3.hdmi-stereo",
                DeviceKind::Output,
                card_id,
            ),
            device(
                "alsa_output.pci-0000_01_00.1.hdmi-stereo",
                DeviceKind::Output,
                "alsa_card.pci-0000_01_00.1",
            ),
        ];
        let inputs = vec![device(
            "alsa_input.pci-0000_00_1f.3.analog-stereo",
            DeviceKind::Input,
            card_id,
        )];

        assert_eq!(
            builtin_device_target(&outputs, &inputs, &cards),
            Some(BuiltinDeviceTarget {
                card_id: card_id.into(),
                profile: Some("output:analog-stereo+input:analog-stereo".into()),
                output_id: None,
                input_id: Some("alsa_input.pci-0000_00_1f.3.analog-stereo".into()),
            })
        );
    }

    #[test]
    fn reset_target_selects_available_builtin_analog_devices() {
        let card_id = "alsa_card.pci-0000_00_1f.3";
        let cards = vec![AudioCard {
            id: card_id.into(),
            name: "Built-in Audio".into(),
            description: card_id.into(),
            active_profile: Some("output:analog-stereo+input:analog-stereo".into()),
            profiles: vec![profile(
                "output:analog-stereo+input:analog-stereo",
                true,
                6565,
            )],
            is_bluetooth: false,
            is_builtin: true,
        }];
        let outputs = vec![
            device(
                "alsa_output.pci-0000_00_1f.3.hdmi-stereo",
                DeviceKind::Output,
                card_id,
            ),
            device(
                "alsa_output.pci-0000_00_1f.3.analog-stereo",
                DeviceKind::Output,
                card_id,
            ),
        ];
        let inputs = vec![device(
            "alsa_input.pci-0000_00_1f.3.analog-stereo",
            DeviceKind::Input,
            card_id,
        )];

        assert_eq!(
            builtin_device_target(&outputs, &inputs, &cards),
            Some(BuiltinDeviceTarget {
                card_id: card_id.into(),
                profile: None,
                output_id: Some("alsa_output.pci-0000_00_1f.3.analog-stereo".into()),
                input_id: Some("alsa_input.pci-0000_00_1f.3.analog-stereo".into()),
            })
        );
    }

    #[test]
    fn reset_target_waits_for_devices_after_analog_profile_is_active() {
        let card_id = "alsa_card.pci-0000_00_1f.3";
        let cards = vec![AudioCard {
            id: card_id.into(),
            name: "Built-in Audio".into(),
            description: card_id.into(),
            active_profile: Some("output:analog-stereo+input:analog-stereo".into()),
            profiles: vec![profile(
                "output:analog-stereo+input:analog-stereo",
                true,
                6565,
            )],
            is_bluetooth: false,
            is_builtin: true,
        }];
        let inputs = vec![device(
            "alsa_input.pci-0000_00_1f.3.analog-stereo",
            DeviceKind::Input,
            card_id,
        )];

        assert_eq!(
            builtin_device_target(&[], &inputs, &cards),
            Some(BuiltinDeviceTarget {
                card_id: card_id.into(),
                profile: Some("output:analog-stereo+input:analog-stereo".into()),
                output_id: None,
                input_id: Some("alsa_input.pci-0000_00_1f.3.analog-stereo".into()),
            })
        );
    }

    #[test]
    fn reset_target_ignores_hdmi_and_unavailable_analog_profiles() {
        let card_id = "alsa_card.pci-0000_00_1f.3";
        let cards = vec![AudioCard {
            id: card_id.into(),
            name: "Built-in Audio".into(),
            description: card_id.into(),
            active_profile: Some("output:hdmi-stereo".into()),
            profiles: vec![
                profile("output:hdmi-stereo", true, 5900),
                profile("output:analog-stereo+input:analog-stereo", false, 6565),
            ],
            is_bluetooth: false,
            is_builtin: true,
        }];
        let outputs = vec![device(
            "alsa_output.pci-0000_00_1f.3.hdmi-stereo",
            DeviceKind::Output,
            card_id,
        )];

        assert_eq!(builtin_device_target(&outputs, &[], &cards), None);
    }
}

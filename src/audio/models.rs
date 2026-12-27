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
}

impl AudioCard {
    pub fn is_bluetooth(&self) -> bool {
        self.is_bluetooth
    }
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
        MAX_VOLUME, MIN_VOLUME, average_volume, validate_channel_volumes, validate_volume,
    };
    use crate::audio::AudioError;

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
}

use super::AudioError;

pub const MIN_VOLUME: f32 = 0.0;
pub const MAX_VOLUME: f32 = 1.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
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
    pub channels: u8,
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

#[derive(Debug, Clone, PartialEq)]
pub struct AudioSnapshot {
    pub outputs: Vec<AudioDevice>,
    pub inputs: Vec<AudioDevice>,
    pub streams: Vec<AudioStream>,
}

pub fn validate_volume(volume: f32) -> Result<(), AudioError> {
    if volume.is_finite() && (MIN_VOLUME..=MAX_VOLUME).contains(&volume) {
        Ok(())
    } else {
        Err(AudioError::InvalidVolume(volume))
    }
}

#[cfg(test)]
mod tests {
    use super::{MAX_VOLUME, MIN_VOLUME, validate_volume};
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
}

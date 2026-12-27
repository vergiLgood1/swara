use std::fmt;

#[derive(Debug, Clone, PartialEq)]
pub enum AudioError {
    BackendUnavailable(String),
    DeviceNotFound(String),
    StreamNotFound(String),
    CardNotFound(String),
    ProfileNotFound(String),
    InvalidVolume(f32),
    OperationFailed(String),
}

impl fmt::Display for AudioError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BackendUnavailable(reason) => {
                write!(f, "audio backend is unavailable: {reason}")
            }
            Self::DeviceNotFound(id) => write!(f, "audio device not found: {id}"),
            Self::StreamNotFound(id) => write!(f, "audio stream not found: {id}"),
            Self::CardNotFound(id) => write!(f, "audio card not found: {id}"),
            Self::ProfileNotFound(name) => write!(f, "card profile not found: {name}"),
            Self::InvalidVolume(volume) => {
                write!(f, "volume must be between 0.0 and 1.0, got {volume}")
            }
            Self::OperationFailed(reason) => write!(f, "audio operation failed: {reason}"),
        }
    }
}

impl std::error::Error for AudioError {}

#[cfg(test)]
mod tests {
    use super::AudioError;

    #[test]
    fn displays_useful_messages() {
        assert_eq!(
            AudioError::DeviceNotFound("sink-1".into()).to_string(),
            "audio device not found: sink-1"
        );
        assert_eq!(
            AudioError::InvalidVolume(1.5).to_string(),
            "volume must be between 0.0 and 1.0, got 1.5"
        );
        assert_eq!(
            AudioError::BackendUnavailable("not running".into()).to_string(),
            "audio backend is unavailable: not running"
        );
    }
}

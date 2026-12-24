mod backend;
mod error;
mod mock;
mod models;
mod pulse;

pub use backend::AudioBackend;
pub use error::AudioError;
pub use mock::MockBackend;
pub use models::{AudioDevice, AudioStream, DeviceKind, MAX_VOLUME, MIN_VOLUME, validate_volume};
pub use pulse::PulseBackend;

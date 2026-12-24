mod backend;
mod commands;
mod error;
mod events;
mod mock;
mod models;
mod pulse;
mod service;

pub use backend::AudioBackend;
pub use commands::AudioCommand;
pub use error::AudioError;
pub use events::{AudioEvent, AudioEventListener, EventConnector};
pub use mock::MockBackend;
pub use models::{
    AudioDevice, AudioSnapshot, AudioStream, DeviceKind, MAX_VOLUME, MIN_VOLUME, validate_volume,
};
pub use pulse::PulseBackend;
pub(crate) use pulse::PulseEventSubscription;
pub use service::{AudioService, AudioUpdate};

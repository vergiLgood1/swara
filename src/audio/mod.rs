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
    AudioCard, AudioDevice, AudioSnapshot, AudioStream, BuiltinDeviceTarget, CardProfile,
    DeviceKind, MAX_VOLUME, MIN_VOLUME, average_volume, builtin_device_target,
    validate_channel_volumes, validate_volume,
};
pub use pulse::PulseBackend;
pub(crate) use pulse::PulseEventSubscription;
pub use service::{AudioService, AudioUpdate};

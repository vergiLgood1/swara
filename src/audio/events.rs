use std::sync::Arc;

use crate::audio::{AudioError, DeviceKind};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AudioEvent {
    DeviceAdded(DeviceKind),
    DeviceRemoved(DeviceKind),
    DeviceChanged(DeviceKind),
    DefaultDeviceChanged,
    StreamAdded,
    StreamRemoved,
    StreamChanged,
    CardChanged,
}

pub type ShutdownHandle = Arc<dyn Fn() + Send + Sync>;

pub trait AudioEventListener: Send {
    fn next_event(&mut self) -> Result<AudioEvent, AudioError>;

    fn shutdown_handle(&self) -> ShutdownHandle;
}

pub type EventConnector =
    Box<dyn Fn() -> Result<Box<dyn AudioEventListener>, AudioError> + Send + 'static>;

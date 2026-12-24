use super::{AudioDevice, AudioError, AudioStream};

pub trait AudioBackend: Send {
    fn name(&self) -> &'static str;

    fn list_output_devices(&self) -> Result<Vec<AudioDevice>, AudioError>;

    fn list_input_devices(&self) -> Result<Vec<AudioDevice>, AudioError>;

    fn list_playback_streams(&self) -> Result<Vec<AudioStream>, AudioError>;

    fn set_device_volume(&self, device_id: &str, volume: f32) -> Result<(), AudioError>;

    fn set_device_mute(&self, device_id: &str, muted: bool) -> Result<(), AudioError>;

    fn set_default_device(&self, device_id: &str) -> Result<(), AudioError>;

    fn set_stream_volume(&self, stream_id: &str, volume: f32) -> Result<(), AudioError>;

    fn set_stream_mute(&self, stream_id: &str, muted: bool) -> Result<(), AudioError>;

    fn move_stream(&self, stream_id: &str, device_id: &str) -> Result<(), AudioError>;
}

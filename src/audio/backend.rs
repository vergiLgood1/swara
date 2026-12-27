use super::{AudioCard, AudioDevice, AudioError, AudioStream, average_volume};

pub trait AudioBackend: Send {
    fn name(&self) -> &'static str;

    fn list_output_devices(&self) -> Result<Vec<AudioDevice>, AudioError>;

    fn list_input_devices(&self) -> Result<Vec<AudioDevice>, AudioError>;

    fn list_playback_streams(&self) -> Result<Vec<AudioStream>, AudioError>;

    fn list_cards(&self) -> Result<Vec<AudioCard>, AudioError> {
        Ok(Vec::new())
    }

    fn set_device_volume(&self, device_id: &str, volume: f32) -> Result<(), AudioError>;

    fn set_device_channel_volumes(
        &self,
        device_id: &str,
        volumes: &[f32],
    ) -> Result<(), AudioError> {
        self.set_device_volume(device_id, average_volume(volumes))
    }

    fn set_device_mute(&self, device_id: &str, muted: bool) -> Result<(), AudioError>;

    fn set_default_device(&self, device_id: &str) -> Result<(), AudioError>;

    fn set_card_profile(&self, card_id: &str, profile_name: &str) -> Result<(), AudioError> {
        let _ = (card_id, profile_name);
        Err(AudioError::OperationFailed(
            "card profile switching is not supported by this backend".into(),
        ))
    }

    fn set_stream_volume(&self, stream_id: &str, volume: f32) -> Result<(), AudioError>;

    fn set_stream_mute(&self, stream_id: &str, muted: bool) -> Result<(), AudioError>;

    fn move_stream(&self, stream_id: &str, device_id: &str) -> Result<(), AudioError>;
}

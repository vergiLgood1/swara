use crate::audio::{AudioBackend, AudioDevice, AudioError, AudioStream};

pub struct AudioState {
    backend: Box<dyn AudioBackend>,
    outputs: Vec<AudioDevice>,
    inputs: Vec<AudioDevice>,
    streams: Vec<AudioStream>,
    last_error: Option<String>,
}

impl AudioState {
    pub fn new(backend: Box<dyn AudioBackend>) -> Self {
        let mut state = Self {
            backend,
            outputs: Vec::new(),
            inputs: Vec::new(),
            streams: Vec::new(),
            last_error: None,
        };
        state.refresh();
        state
    }

    pub fn backend_name(&self) -> &'static str {
        self.backend.name()
    }

    pub fn refresh(&mut self) {
        match self.load_snapshot() {
            Ok(snapshot) => {
                self.outputs = snapshot.outputs;
                self.inputs = snapshot.inputs;
                self.streams = snapshot.streams;
                self.last_error = None;
            }
            Err(error) => {
                self.last_error = Some(error.to_string());
            }
        }
    }

    fn load_snapshot(&self) -> Result<Snapshot, AudioError> {
        Ok(Snapshot {
            outputs: self.backend.list_output_devices()?,
            inputs: self.backend.list_input_devices()?,
            streams: self.backend.list_playback_streams()?,
        })
    }

    pub fn outputs(&self) -> &[AudioDevice] {
        &self.outputs
    }

    pub fn inputs(&self) -> &[AudioDevice] {
        &self.inputs
    }

    pub fn playback_streams(&self) -> &[AudioStream] {
        &self.streams
    }

    pub fn device(&self, device_id: &str) -> Option<&AudioDevice> {
        self.outputs
            .iter()
            .chain(self.inputs.iter())
            .find(|device| device.id == device_id)
    }

    pub fn stream(&self, stream_id: &str) -> Option<&AudioStream> {
        self.streams.iter().find(|stream| stream.id == stream_id)
    }

    pub fn last_error(&self) -> Option<&str> {
        self.last_error.as_deref()
    }

    pub fn set_device_volume(&mut self, device_id: &str, volume: f32) {
        let result = self.backend.set_device_volume(device_id, volume);
        self.handle_result(result);
    }

    pub fn set_device_mute(&mut self, device_id: &str, muted: bool) {
        let result = self.backend.set_device_mute(device_id, muted);
        self.handle_result(result);
    }

    pub fn set_default_device(&mut self, device_id: &str) {
        let result = self.backend.set_default_device(device_id);
        self.handle_result(result);
    }

    pub fn set_stream_volume(&mut self, stream_id: &str, volume: f32) {
        let result = self.backend.set_stream_volume(stream_id, volume);
        self.handle_result(result);
    }

    pub fn set_stream_mute(&mut self, stream_id: &str, muted: bool) {
        let result = self.backend.set_stream_mute(stream_id, muted);
        self.handle_result(result);
    }

    pub fn move_stream(&mut self, stream_id: &str, device_id: &str) {
        let result = self.backend.move_stream(stream_id, device_id);
        self.handle_result(result);
    }

    fn handle_result(&mut self, result: Result<(), AudioError>) {
        match result {
            Ok(()) => self.refresh(),
            Err(error) => self.last_error = Some(error.to_string()),
        }
    }
}

struct Snapshot {
    outputs: Vec<AudioDevice>,
    inputs: Vec<AudioDevice>,
    streams: Vec<AudioStream>,
}

#[cfg(test)]
mod tests {
    use super::AudioState;
    use crate::audio::MockBackend;

    #[test]
    fn loads_initial_snapshot_from_backend() {
        let state = AudioState::new(Box::new(MockBackend::new()));

        assert_eq!(state.outputs().len(), 2);
        assert_eq!(state.inputs().len(), 1);
        assert_eq!(state.playback_streams().len(), 2);
        assert_eq!(state.backend_name(), "Mock backend");
        assert_eq!(state.last_error(), None);
    }

    #[test]
    fn applies_backend_changes() {
        let mut state = AudioState::new(Box::new(MockBackend::new()));

        state.set_device_volume("output-speakers", 0.2);
        state.set_stream_mute("stream-firefox", true);
        state.move_stream("stream-firefox", "output-headphones");

        assert_eq!(state.device("output-speakers").unwrap().volume, 0.2);
        assert!(state.stream("stream-firefox").unwrap().muted);
        assert_eq!(
            state.stream("stream-firefox").unwrap().device_id,
            "output-headphones"
        );
    }

    #[test]
    fn records_backend_errors_without_crashing() {
        let mut state = AudioState::new(Box::new(MockBackend::new()));

        state.set_device_volume("missing", 0.5);

        assert!(state.last_error().is_some());
        assert_eq!(state.outputs().len(), 2);
    }
}

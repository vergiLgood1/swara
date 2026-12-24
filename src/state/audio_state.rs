use crate::audio::{AudioDevice, AudioStream, AudioUpdate, DeviceKind, validate_volume};

pub struct AudioState {
    backend_name: &'static str,
    outputs: Vec<AudioDevice>,
    inputs: Vec<AudioDevice>,
    streams: Vec<AudioStream>,
    last_error: Option<String>,
    loaded: bool,
}

impl AudioState {
    pub fn new(backend_name: &'static str) -> Self {
        Self {
            backend_name,
            outputs: Vec::new(),
            inputs: Vec::new(),
            streams: Vec::new(),
            last_error: None,
            loaded: false,
        }
    }

    pub fn backend_name(&self) -> &'static str {
        self.backend_name
    }

    pub fn apply_update(&mut self, update: AudioUpdate) {
        match update {
            AudioUpdate::Snapshot(snapshot) => {
                self.outputs = snapshot.outputs;
                self.inputs = snapshot.inputs;
                self.streams = snapshot.streams;
                self.last_error = None;
                self.loaded = true;
            }
            AudioUpdate::Error(error) => {
                self.last_error = Some(error);
            }
        }
    }

    pub fn is_loading(&self) -> bool {
        !self.loaded && self.last_error.is_none()
    }

    pub fn is_unavailable(&self) -> bool {
        !self.loaded && self.last_error.is_some()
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

    pub fn apply_device_volume(&mut self, device_id: &str, volume: f32) {
        if validate_volume(volume).is_ok()
            && let Some(device) = self.device_mut(device_id)
        {
            device.volume = volume;
        }
    }

    pub fn apply_device_mute(&mut self, device_id: &str, muted: bool) {
        if let Some(device) = self.device_mut(device_id) {
            device.muted = muted;
        }
    }

    pub fn apply_default_device(&mut self, device_id: &str) {
        let kind = self.device(device_id).map(|device| device.kind);
        match kind {
            Some(DeviceKind::Output) => {
                for device in &mut self.outputs {
                    device.is_default = device.id == device_id;
                }
            }
            Some(DeviceKind::Input) => {
                for device in &mut self.inputs {
                    device.is_default = device.id == device_id;
                }
            }
            None => {}
        }
    }

    pub fn apply_stream_volume(&mut self, stream_id: &str, volume: f32) {
        if validate_volume(volume).is_ok()
            && let Some(stream) = self.stream_mut(stream_id)
        {
            stream.volume = volume;
        }
    }

    pub fn apply_stream_mute(&mut self, stream_id: &str, muted: bool) {
        if let Some(stream) = self.stream_mut(stream_id) {
            stream.muted = muted;
        }
    }

    pub fn apply_move_stream(&mut self, stream_id: &str, device_id: &str) {
        if !self.outputs.iter().any(|device| device.id == device_id) {
            return;
        }
        if let Some(stream) = self.stream_mut(stream_id) {
            stream.device_id = device_id.to_owned();
        }
    }

    fn device_mut(&mut self, device_id: &str) -> Option<&mut AudioDevice> {
        self.outputs
            .iter_mut()
            .chain(self.inputs.iter_mut())
            .find(|device| device.id == device_id)
    }

    fn stream_mut(&mut self, stream_id: &str) -> Option<&mut AudioStream> {
        self.streams
            .iter_mut()
            .find(|stream| stream.id == stream_id)
    }
}

#[cfg(test)]
mod tests {
    use super::AudioState;
    use crate::audio::{
        AudioBackend, AudioDevice, AudioSnapshot, AudioStream, AudioUpdate, MockBackend,
    };

    fn mock_snapshot() -> AudioSnapshot {
        let backend = MockBackend::new();
        AudioSnapshot {
            outputs: backend.list_output_devices().unwrap(),
            inputs: backend.list_input_devices().unwrap(),
            streams: backend.list_playback_streams().unwrap(),
        }
    }

    fn populated_state() -> AudioState {
        let mut state = AudioState::new("Mock backend");
        state.apply_update(AudioUpdate::Snapshot(mock_snapshot()));
        state
    }

    #[test]
    fn starts_empty_with_backend_name() {
        let state = AudioState::new("Mock backend");

        assert!(state.outputs().is_empty());
        assert!(state.inputs().is_empty());
        assert!(state.playback_streams().is_empty());
        assert_eq!(state.backend_name(), "Mock backend");
        assert_eq!(state.last_error(), None);
        assert!(state.is_loading());
        assert!(!state.is_unavailable());
    }

    #[test]
    fn reports_unavailable_after_initial_error() {
        let mut state = AudioState::new("Mock backend");

        state.apply_update(AudioUpdate::Error("offline".into()));

        assert!(state.is_unavailable());
        assert!(!state.is_loading());
    }

    #[test]
    fn applies_snapshot_and_clears_error() {
        let mut state = AudioState::new("Mock backend");
        state.apply_update(AudioUpdate::Error("temporary failure".into()));

        state.apply_update(AudioUpdate::Snapshot(mock_snapshot()));

        assert_eq!(state.outputs().len(), 2);
        assert_eq!(state.inputs().len(), 1);
        assert_eq!(state.playback_streams().len(), 2);
        assert_eq!(state.last_error(), None);
        assert!(!state.is_loading());
        assert!(!state.is_unavailable());
    }

    #[test]
    fn error_keeps_existing_data_visible() {
        let mut state = populated_state();

        state.apply_update(AudioUpdate::Error("disconnected".into()));

        assert_eq!(state.last_error(), Some("disconnected"));
        assert_eq!(state.outputs().len(), 2);
        assert_eq!(state.playback_streams().len(), 2);
        assert!(!state.is_loading());
        assert!(!state.is_unavailable());
    }

    #[test]
    fn snapshot_replaces_removed_devices_and_streams() {
        let mut state = populated_state();
        let mut snapshot = mock_snapshot();
        snapshot.outputs.truncate(1);
        snapshot
            .streams
            .retain(|stream| stream.id != "stream-firefox");

        state.apply_update(AudioUpdate::Snapshot(snapshot));

        assert_eq!(state.outputs().len(), 1);
        assert!(state.stream("stream-firefox").is_none());
        assert!(state.stream("stream-spotify").is_some());
    }

    #[test]
    fn applies_optimistic_device_and_stream_controls_locally() {
        let mut state = populated_state();

        state.apply_device_volume("output-speakers", 0.2);
        state.apply_device_mute("input-microphone", true);
        state.apply_default_device("output-headphones");
        state.apply_stream_volume("stream-firefox", 0.85);
        state.apply_stream_mute("stream-firefox", true);
        state.apply_move_stream("stream-firefox", "output-headphones");

        assert_eq!(state.device("output-speakers").unwrap().volume, 0.2);
        assert!(state.device("input-microphone").unwrap().muted);
        assert!(!state.device("output-speakers").unwrap().is_default);
        assert!(state.device("output-headphones").unwrap().is_default);
        assert!(state.device("input-microphone").unwrap().is_default);
        assert_eq!(state.stream("stream-firefox").unwrap().volume, 0.85);
        assert!(state.stream("stream-firefox").unwrap().muted);
        assert_eq!(
            state.stream("stream-firefox").unwrap().device_id,
            "output-headphones"
        );
    }

    #[test]
    fn ignores_invalid_or_unknown_local_mutations() {
        let mut state = populated_state();

        state.apply_device_volume("output-speakers", f32::NAN);
        state.apply_device_volume("output-speakers", 2.0);
        state.apply_device_volume("missing", 0.5);
        state.apply_stream_volume("stream-firefox", -1.0);
        state.apply_stream_mute("missing", true);
        state.apply_move_stream("stream-firefox", "input-microphone");
        state.apply_move_stream("missing", "output-headphones");
        state.apply_default_device("missing");

        assert_eq!(state.device("output-speakers").unwrap().volume, 0.65);
        assert_eq!(state.stream("stream-firefox").unwrap().volume, 0.5);
        assert!(!state.stream("stream-firefox").unwrap().muted);
        assert_eq!(
            state.stream("stream-firefox").unwrap().device_id,
            "output-speakers"
        );
        assert!(state.device("output-speakers").unwrap().is_default);
    }

    fn _assert_types(_: AudioDevice, _: AudioStream) {}
}

use crate::audio::{AudioBackend, AudioDevice, AudioError, AudioStream, DeviceKind};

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
        self.finish_mutation(result, |state| {
            if let Some(device) = state.device_mut(device_id) {
                device.volume = volume;
            }
        });
    }

    pub fn set_device_mute(&mut self, device_id: &str, muted: bool) {
        let result = self.backend.set_device_mute(device_id, muted);
        self.finish_mutation(result, |state| {
            if let Some(device) = state.device_mut(device_id) {
                device.muted = muted;
            }
        });
    }

    pub fn set_default_device(&mut self, device_id: &str) {
        let kind = self.device(device_id).map(|device| device.kind);
        let result = self.backend.set_default_device(device_id);
        self.finish_mutation(result, |state| match kind {
            Some(DeviceKind::Output) => {
                for device in &mut state.outputs {
                    device.is_default = device.id == device_id;
                }
            }
            Some(DeviceKind::Input) => {
                for device in &mut state.inputs {
                    device.is_default = device.id == device_id;
                }
            }
            None => {}
        });
    }

    pub fn set_stream_volume(&mut self, stream_id: &str, volume: f32) {
        let result = self.backend.set_stream_volume(stream_id, volume);
        self.finish_mutation(result, |state| {
            if let Some(stream) = state.stream_mut(stream_id) {
                stream.volume = volume;
            }
        });
    }

    pub fn set_stream_mute(&mut self, stream_id: &str, muted: bool) {
        let result = self.backend.set_stream_mute(stream_id, muted);
        self.finish_mutation(result, |state| {
            if let Some(stream) = state.stream_mut(stream_id) {
                stream.muted = muted;
            }
        });
    }

    pub fn move_stream(&mut self, stream_id: &str, device_id: &str) {
        let result = self.backend.move_stream(stream_id, device_id);
        self.finish_mutation(result, |state| {
            if let Some(stream) = state.stream_mut(stream_id) {
                stream.device_id = device_id.to_owned();
            }
        });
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

    fn finish_mutation(&mut self, result: Result<(), AudioError>, apply: impl FnOnce(&mut Self)) {
        match result {
            Ok(()) => {
                apply(self);
                self.last_error = None;
            }
            Err(error) => {
                self.last_error = Some(error.to_string());
            }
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
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

    use super::AudioState;
    use crate::audio::{AudioBackend, AudioDevice, AudioError, AudioStream, MockBackend};

    #[derive(Clone)]
    struct TestControls {
        list_calls: Arc<AtomicUsize>,
        available: Arc<AtomicBool>,
        fail_mutations: Arc<AtomicBool>,
    }

    struct TestBackend {
        inner: MockBackend,
        controls: TestControls,
    }

    impl TestBackend {
        fn ensure_available(&self) -> Result<(), AudioError> {
            if self.controls.available.load(Ordering::SeqCst) {
                Ok(())
            } else {
                Err(AudioError::BackendUnavailable("offline".into()))
            }
        }

        fn ensure_mutation(&self) -> Result<(), AudioError> {
            self.ensure_available()?;
            if self.controls.fail_mutations.load(Ordering::SeqCst) {
                Err(AudioError::OperationFailed("forced failure".into()))
            } else {
                Ok(())
            }
        }

        fn count_list(&self) -> Result<(), AudioError> {
            self.ensure_available()?;
            self.controls.list_calls.fetch_add(1, Ordering::SeqCst);
            Ok(())
        }
    }

    fn test_backend() -> (Box<TestBackend>, TestControls) {
        let controls = TestControls {
            list_calls: Arc::new(AtomicUsize::new(0)),
            available: Arc::new(AtomicBool::new(true)),
            fail_mutations: Arc::new(AtomicBool::new(false)),
        };
        (
            Box::new(TestBackend {
                inner: MockBackend::new(),
                controls: controls.clone(),
            }),
            controls,
        )
    }

    impl AudioBackend for TestBackend {
        fn name(&self) -> &'static str {
            "Test backend"
        }

        fn list_output_devices(&self) -> Result<Vec<AudioDevice>, AudioError> {
            self.count_list()?;
            self.inner.list_output_devices()
        }

        fn list_input_devices(&self) -> Result<Vec<AudioDevice>, AudioError> {
            self.count_list()?;
            self.inner.list_input_devices()
        }

        fn list_playback_streams(&self) -> Result<Vec<AudioStream>, AudioError> {
            self.count_list()?;
            self.inner.list_playback_streams()
        }

        fn set_device_volume(&self, device_id: &str, volume: f32) -> Result<(), AudioError> {
            self.ensure_mutation()?;
            self.inner.set_device_volume(device_id, volume)
        }

        fn set_device_mute(&self, device_id: &str, muted: bool) -> Result<(), AudioError> {
            self.ensure_mutation()?;
            self.inner.set_device_mute(device_id, muted)
        }

        fn set_default_device(&self, device_id: &str) -> Result<(), AudioError> {
            self.ensure_mutation()?;
            self.inner.set_default_device(device_id)
        }

        fn set_stream_volume(&self, stream_id: &str, volume: f32) -> Result<(), AudioError> {
            self.ensure_mutation()?;
            self.inner.set_stream_volume(stream_id, volume)
        }

        fn set_stream_mute(&self, stream_id: &str, muted: bool) -> Result<(), AudioError> {
            self.ensure_mutation()?;
            self.inner.set_stream_mute(stream_id, muted)
        }

        fn move_stream(&self, stream_id: &str, device_id: &str) -> Result<(), AudioError> {
            self.ensure_mutation()?;
            self.inner.move_stream(stream_id, device_id)
        }
    }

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
    fn successful_mutations_update_state_without_reloading() {
        let (backend, controls) = test_backend();
        let mut state = AudioState::new(backend);
        assert_eq!(controls.list_calls.load(Ordering::SeqCst), 3);

        state.set_device_volume("output-speakers", 0.2);
        state.set_device_mute("input-microphone", true);
        state.set_default_device("output-headphones");
        state.set_stream_volume("stream-firefox", 0.85);
        state.set_stream_mute("stream-firefox", true);
        state.move_stream("stream-firefox", "output-headphones");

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
        assert_eq!(state.last_error(), None);
        assert_eq!(controls.list_calls.load(Ordering::SeqCst), 3);
    }

    #[test]
    fn failed_mutations_leave_state_unchanged_and_clear_error_on_success() {
        let (backend, controls) = test_backend();
        controls.fail_mutations.store(true, Ordering::SeqCst);
        let mut state = AudioState::new(backend);

        state.set_device_volume("output-speakers", 0.2);
        assert_eq!(state.device("output-speakers").unwrap().volume, 0.65);
        assert!(state.last_error().is_some());

        controls.fail_mutations.store(false, Ordering::SeqCst);
        state.set_device_mute("output-speakers", true);

        assert!(state.device("output-speakers").unwrap().muted);
        assert_eq!(state.last_error(), None);
        assert_eq!(controls.list_calls.load(Ordering::SeqCst), 3);
    }

    #[test]
    fn refresh_recovers_after_initial_backend_failure() {
        let (backend, controls) = test_backend();
        controls.available.store(false, Ordering::SeqCst);
        let mut state = AudioState::new(backend);

        assert!(state.outputs().is_empty());
        assert!(state.inputs().is_empty());
        assert!(state.playback_streams().is_empty());
        assert!(state.last_error().is_some());

        controls.available.store(true, Ordering::SeqCst);
        state.refresh();

        assert_eq!(state.outputs().len(), 2);
        assert_eq!(state.inputs().len(), 1);
        assert_eq!(state.playback_streams().len(), 2);
        assert_eq!(state.last_error(), None);
        assert_eq!(controls.list_calls.load(Ordering::SeqCst), 3);
    }

    #[test]
    fn records_backend_errors_without_crashing() {
        let mut state = AudioState::new(Box::new(MockBackend::new()));

        state.set_device_volume("missing", 0.5);

        assert!(state.last_error().is_some());
        assert_eq!(state.outputs().len(), 2);
    }
}

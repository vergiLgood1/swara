use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, TryRecvError};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use async_channel::{Receiver, Sender};

use crate::audio::events::ShutdownHandle;
use crate::audio::{
    AudioBackend, AudioCommand, AudioError, AudioEventListener, AudioSnapshot, EventConnector,
    PulseBackend, PulseEventSubscription,
};

type CancelSlot = Arc<Mutex<Option<ShutdownHandle>>>;

const EVENT_RETRY_DELAY: Duration = Duration::from_millis(300);
const WORKER_BATCH_LIMIT: usize = 64;

#[derive(Debug, Clone, PartialEq)]
pub enum AudioUpdate {
    Snapshot(AudioSnapshot),
    Error(String),
}

enum WorkerInput {
    Command(AudioCommand),
    Resync,
    Event,
    EventError(String),
    Shutdown,
}

pub struct AudioService {
    commands: mpsc::Sender<WorkerInput>,
    updates: Receiver<AudioUpdate>,
    backend_name: &'static str,
    stop: Arc<AtomicBool>,
    cancel_event: CancelSlot,
    worker: Option<JoinHandle<()>>,
    event_thread: Option<JoinHandle<()>>,
}

impl AudioService {
    pub fn new() -> Self {
        Self::spawn(
            Box::new(PulseBackend::new()),
            Box::new(|| {
                PulseEventSubscription::connect_env()
                    .map(|subscription| Box::new(subscription) as Box<dyn AudioEventListener>)
            }),
        )
    }

    fn spawn(backend: Box<dyn AudioBackend>, connect_events: EventConnector) -> Self {
        let backend_name = backend.name();
        let (command_tx, command_rx) = mpsc::channel();
        let (update_tx, update_rx) = async_channel::unbounded();
        let stop = Arc::new(AtomicBool::new(false));
        let cancel_event: CancelSlot = Arc::new(Mutex::new(None));

        let worker_stop = Arc::clone(&stop);
        let worker_update_tx = update_tx.clone();
        let worker = match thread::Builder::new()
            .name("swara-audio".to_string())
            .spawn(move || {
                worker_loop(backend, command_rx, update_tx, worker_stop);
            }) {
            Ok(handle) => Some(handle),
            Err(error) => {
                let _ = worker_update_tx.try_send(AudioUpdate::Error(format!(
                    "failed to start audio worker: {error}"
                )));
                None
            }
        };

        let event_thread = if worker.is_some() {
            let event_input_tx = command_tx.clone();
            let event_stop = Arc::clone(&stop);
            let event_cancel = Arc::clone(&cancel_event);
            match thread::Builder::new()
                .name("swara-audio-events".to_string())
                .spawn(move || {
                    event_loop(connect_events, event_input_tx, event_stop, event_cancel);
                }) {
                Ok(handle) => Some(handle),
                Err(error) => {
                    let _ = command_tx.send(WorkerInput::EventError(format!(
                        "failed to start audio event listener: {error}"
                    )));
                    None
                }
            }
        } else {
            None
        };

        Self {
            commands: command_tx,
            updates: update_rx,
            backend_name,
            stop,
            cancel_event,
            worker,
            event_thread,
        }
    }

    pub fn backend_name(&self) -> &'static str {
        self.backend_name
    }

    pub fn subscribe(&self) -> Receiver<AudioUpdate> {
        self.updates.clone()
    }

    pub fn refresh(&self) {
        self.send(AudioCommand::Refresh);
    }

    pub fn set_device_volume(&self, device_id: &str, volume: f32) {
        self.send(AudioCommand::SetDeviceVolume {
            device_id: device_id.to_owned(),
            volume,
        });
    }

    pub fn set_device_channel_volumes(&self, device_id: &str, volumes: &[f32]) {
        self.send(AudioCommand::SetDeviceChannelVolumes {
            device_id: device_id.to_owned(),
            volumes: volumes.to_vec(),
        });
    }

    pub fn set_device_mute(&self, device_id: &str, muted: bool) {
        self.send(AudioCommand::SetDeviceMute {
            device_id: device_id.to_owned(),
            muted,
        });
    }

    pub fn set_default_device(&self, device_id: &str) {
        self.send(AudioCommand::SetDefaultDevice {
            device_id: device_id.to_owned(),
        });
    }

    pub fn set_card_profile(&self, card_id: &str, profile_name: &str) {
        self.send(AudioCommand::SetCardProfile {
            card_id: card_id.to_owned(),
            profile_name: profile_name.to_owned(),
        });
    }

    pub fn set_stream_volume(&self, stream_id: &str, volume: f32) {
        self.send(AudioCommand::SetStreamVolume {
            stream_id: stream_id.to_owned(),
            volume,
        });
    }

    pub fn set_stream_mute(&self, stream_id: &str, muted: bool) {
        self.send(AudioCommand::SetStreamMute {
            stream_id: stream_id.to_owned(),
            muted,
        });
    }

    pub fn move_stream(&self, stream_id: &str, device_id: &str) {
        self.send(AudioCommand::MoveStream {
            stream_id: stream_id.to_owned(),
            device_id: device_id.to_owned(),
        });
    }

    fn send(&self, command: AudioCommand) {
        let _ = self.commands.send(WorkerInput::Command(command));
    }
}

impl Default for AudioService {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for AudioService {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
        let _ = self.commands.send(WorkerInput::Shutdown);
        if let Some(cancel) = self
            .cancel_event
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .take()
        {
            cancel();
        }
        if let Some(handle) = self.event_thread.take() {
            let _ = handle.join();
        }
        if let Some(handle) = self.worker.take() {
            let _ = handle.join();
        }
    }
}

fn worker_loop(
    backend: Box<dyn AudioBackend>,
    commands: mpsc::Receiver<WorkerInput>,
    updates: Sender<AudioUpdate>,
    stop: Arc<AtomicBool>,
) {
    let mut initial = Some(WorkerInput::Command(AudioCommand::Refresh));

    while !stop.load(Ordering::SeqCst) {
        let first = match initial.take() {
            Some(input) => input,
            None => match commands.recv() {
                Ok(input) => input,
                Err(_) => break,
            },
        };

        let mut batch = Vec::with_capacity(8);
        batch.push(first);
        while batch.len() < WORKER_BATCH_LIMIT {
            match commands.try_recv() {
                Ok(input) => batch.push(input),
                Err(TryRecvError::Empty) | Err(TryRecvError::Disconnected) => break,
            }
        }

        let mut needs_refresh = false;
        let mut command_error = None;
        let mut event_error = None;
        let mut shutdown = false;

        for input in batch {
            match input {
                WorkerInput::Shutdown => {
                    shutdown = true;
                    break;
                }
                WorkerInput::Command(AudioCommand::Refresh) => needs_refresh = true,
                WorkerInput::Command(command) => {
                    needs_refresh = true;
                    if let Err(error) = execute_command(backend.as_ref(), command) {
                        command_error = Some(error.to_string());
                    }
                }
                WorkerInput::Resync | WorkerInput::Event => needs_refresh = true,
                WorkerInput::EventError(error) => {
                    needs_refresh = true;
                    event_error = Some(error);
                }
            }
        }

        if shutdown {
            break;
        }
        if !needs_refresh {
            continue;
        }

        match load_snapshot(backend.as_ref()) {
            Ok(snapshot) => {
                if updates
                    .send_blocking(AudioUpdate::Snapshot(snapshot))
                    .is_err()
                {
                    break;
                }
                if let Some(error) = command_error.or(event_error) {
                    if updates.send_blocking(AudioUpdate::Error(error)).is_err() {
                        break;
                    }
                }
            }
            Err(error) => {
                let message = command_error
                    .or(event_error)
                    .unwrap_or_else(|| error.to_string());
                if updates.send_blocking(AudioUpdate::Error(message)).is_err() {
                    break;
                }
            }
        }
    }
}

fn execute_command(backend: &dyn AudioBackend, command: AudioCommand) -> Result<(), AudioError> {
    match command {
        AudioCommand::Refresh => Ok(()),
        AudioCommand::SetDeviceVolume { device_id, volume } => {
            backend.set_device_volume(&device_id, volume)
        }
        AudioCommand::SetDeviceChannelVolumes { device_id, volumes } => {
            backend.set_device_channel_volumes(&device_id, &volumes)
        }
        AudioCommand::SetDeviceMute { device_id, muted } => {
            backend.set_device_mute(&device_id, muted)
        }
        AudioCommand::SetDefaultDevice { device_id } => backend.set_default_device(&device_id),
        AudioCommand::SetCardProfile {
            card_id,
            profile_name,
        } => backend.set_card_profile(&card_id, &profile_name),
        AudioCommand::SetStreamVolume { stream_id, volume } => {
            backend.set_stream_volume(&stream_id, volume)
        }
        AudioCommand::SetStreamMute { stream_id, muted } => {
            backend.set_stream_mute(&stream_id, muted)
        }
        AudioCommand::MoveStream {
            stream_id,
            device_id,
        } => backend.move_stream(&stream_id, &device_id),
    }
}

fn load_snapshot(backend: &dyn AudioBackend) -> Result<AudioSnapshot, AudioError> {
    Ok(AudioSnapshot {
        outputs: backend.list_output_devices()?,
        inputs: backend.list_input_devices()?,
        streams: backend.list_playback_streams()?,
        cards: backend.list_cards()?,
    })
}

fn event_loop(
    connect_events: EventConnector,
    commands: mpsc::Sender<WorkerInput>,
    stop: Arc<AtomicBool>,
    cancel_event: CancelSlot,
) {
    let mut last_reported_error: Option<String> = None;

    while !stop.load(Ordering::SeqCst) {
        match connect_events() {
            Ok(mut listener) => {
                last_reported_error = None;
                let shutdown = listener.shutdown_handle();
                *cancel_event
                    .lock()
                    .unwrap_or_else(|poisoned| poisoned.into_inner()) = Some(shutdown.clone());
                if stop.load(Ordering::SeqCst) {
                    shutdown();
                    break;
                }
                if commands.send(WorkerInput::Resync).is_err() {
                    return;
                }

                loop {
                    match listener.next_event() {
                        Ok(_event) => {
                            if commands.send(WorkerInput::Event).is_err() {
                                return;
                            }
                        }
                        Err(error) => {
                            if !stop.load(Ordering::SeqCst) {
                                report_event_error(
                                    &commands,
                                    &mut last_reported_error,
                                    error.to_string(),
                                );
                            }
                            break;
                        }
                    }
                    if stop.load(Ordering::SeqCst) {
                        break;
                    }
                }

                cancel_event
                    .lock()
                    .unwrap_or_else(|poisoned| poisoned.into_inner())
                    .take();
                if stop.load(Ordering::SeqCst) {
                    break;
                }
            }
            Err(error) => {
                if !stop.load(Ordering::SeqCst) {
                    report_event_error(&commands, &mut last_reported_error, error.to_string());
                }
            }
        }

        let deadline = Instant::now() + EVENT_RETRY_DELAY;
        while !stop.load(Ordering::SeqCst) && Instant::now() < deadline {
            thread::sleep(Duration::from_millis(25));
        }
    }
}

fn report_event_error(
    commands: &mpsc::Sender<WorkerInput>,
    last_reported: &mut Option<String>,
    message: String,
) {
    if last_reported.as_deref() == Some(&message) {
        return;
    }
    let _ = commands.send(WorkerInput::EventError(message.clone()));
    *last_reported = Some(message);
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
    use std::sync::{Arc, Condvar, Mutex};
    use std::time::{Duration, Instant};

    use async_channel::Receiver;

    use super::{AudioService, AudioUpdate, WorkerInput, event_loop, worker_loop};
    use crate::audio::{
        AudioBackend, AudioDevice, AudioError, AudioEvent, AudioEventListener, AudioStream,
        EventConnector, MockBackend,
    };

    struct EventGate {
        stopped: Mutex<bool>,
        condvar: Condvar,
    }

    impl EventGate {
        fn new() -> Arc<Self> {
            Arc::new(Self {
                stopped: Mutex::new(false),
                condvar: Condvar::new(),
            })
        }

        fn stop(&self) {
            let mut stopped = self
                .stopped
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            *stopped = true;
            self.condvar.notify_all();
        }
    }

    struct GateListener {
        gate: Arc<EventGate>,
        stopped: Arc<AtomicBool>,
    }

    impl AudioEventListener for GateListener {
        fn next_event(&mut self) -> Result<AudioEvent, AudioError> {
            let mut stopped = self
                .gate
                .stopped
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            loop {
                if *stopped {
                    return Err(AudioError::BackendUnavailable("stopped".into()));
                }
                stopped = self
                    .gate
                    .condvar
                    .wait(stopped)
                    .unwrap_or_else(|poisoned| poisoned.into_inner());
            }
        }

        fn shutdown_handle(&self) -> Arc<dyn Fn() + Send + Sync> {
            let gate = Arc::clone(&self.gate);
            let stopped = Arc::clone(&self.stopped);
            Arc::new(move || {
                stopped.store(true, Ordering::SeqCst);
                gate.stop();
            })
        }
    }

    fn gate_connector(gate: Arc<EventGate>, stopped: Arc<AtomicBool>) -> EventConnector {
        Box::new(move || {
            Ok(Box::new(GateListener {
                gate: Arc::clone(&gate),
                stopped: Arc::clone(&stopped),
            }) as Box<dyn AudioEventListener>)
        })
    }

    fn wait_for_update(
        updates: &Receiver<AudioUpdate>,
        timeout: Duration,
        mut matches: impl FnMut(&AudioUpdate) -> bool,
    ) -> AudioUpdate {
        let deadline = Instant::now() + timeout;
        loop {
            match updates.try_recv() {
                Ok(update) => {
                    if matches(&update) {
                        return update;
                    }
                }
                Err(async_channel::TryRecvError::Empty) => {
                    assert!(
                        Instant::now() < deadline,
                        "timed out waiting for audio update"
                    );
                    std::thread::sleep(Duration::from_millis(5));
                }
                Err(async_channel::TryRecvError::Closed) => {
                    panic!("audio update channel closed")
                }
            }
        }
    }

    struct ErrorListener;

    impl AudioEventListener for ErrorListener {
        fn next_event(&mut self) -> Result<AudioEvent, AudioError> {
            Err(AudioError::BackendUnavailable(
                "listener disconnected".into(),
            ))
        }

        fn shutdown_handle(&self) -> Arc<dyn Fn() + Send + Sync> {
            Arc::new(|| {})
        }
    }

    struct CountingBackend {
        list_calls: Arc<AtomicUsize>,
        fail: Arc<AtomicBool>,
    }

    impl CountingBackend {
        fn list(&self) -> Result<Vec<AudioDevice>, AudioError> {
            self.list_calls.fetch_add(1, Ordering::SeqCst);
            if self.fail.load(Ordering::SeqCst) {
                Err(AudioError::BackendUnavailable("backend down".into()))
            } else {
                Ok(Vec::new())
            }
        }
    }

    impl AudioBackend for CountingBackend {
        fn name(&self) -> &'static str {
            "Counting backend"
        }

        fn list_output_devices(&self) -> Result<Vec<AudioDevice>, AudioError> {
            self.list()
        }

        fn list_input_devices(&self) -> Result<Vec<AudioDevice>, AudioError> {
            Ok(Vec::new())
        }

        fn list_playback_streams(&self) -> Result<Vec<AudioStream>, AudioError> {
            Ok(Vec::new())
        }

        fn set_device_volume(&self, _device_id: &str, _volume: f32) -> Result<(), AudioError> {
            Ok(())
        }

        fn set_device_mute(&self, _device_id: &str, _muted: bool) -> Result<(), AudioError> {
            Ok(())
        }

        fn set_default_device(&self, _device_id: &str) -> Result<(), AudioError> {
            Ok(())
        }

        fn set_stream_volume(&self, _stream_id: &str, _volume: f32) -> Result<(), AudioError> {
            Ok(())
        }

        fn set_stream_mute(&self, _stream_id: &str, _muted: bool) -> Result<(), AudioError> {
            Ok(())
        }

        fn move_stream(&self, _stream_id: &str, _device_id: &str) -> Result<(), AudioError> {
            Ok(())
        }
    }

    struct GatedBackend {
        gate: Arc<(Mutex<bool>, Condvar)>,
    }

    impl GatedBackend {
        fn wait(&self) {
            let (lock, condvar) = &*self.gate;
            let mut released = lock.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
            while !*released {
                released = condvar
                    .wait(released)
                    .unwrap_or_else(|poisoned| poisoned.into_inner());
            }
        }
    }

    impl AudioBackend for GatedBackend {
        fn name(&self) -> &'static str {
            "Gated backend"
        }

        fn list_output_devices(&self) -> Result<Vec<AudioDevice>, AudioError> {
            self.wait();
            Ok(Vec::new())
        }

        fn list_input_devices(&self) -> Result<Vec<AudioDevice>, AudioError> {
            self.wait();
            Ok(Vec::new())
        }

        fn list_playback_streams(&self) -> Result<Vec<AudioStream>, AudioError> {
            self.wait();
            Ok(Vec::new())
        }

        fn set_device_volume(&self, _device_id: &str, _volume: f32) -> Result<(), AudioError> {
            Ok(())
        }

        fn set_device_mute(&self, _device_id: &str, _muted: bool) -> Result<(), AudioError> {
            Ok(())
        }

        fn set_default_device(&self, _device_id: &str) -> Result<(), AudioError> {
            Ok(())
        }

        fn set_stream_volume(&self, _stream_id: &str, _volume: f32) -> Result<(), AudioError> {
            Ok(())
        }

        fn set_stream_mute(&self, _stream_id: &str, _muted: bool) -> Result<(), AudioError> {
            Ok(())
        }

        fn move_stream(&self, _stream_id: &str, _device_id: &str) -> Result<(), AudioError> {
            Ok(())
        }
    }

    #[test]
    fn loads_snapshot_and_runs_commands_on_worker() {
        let gate = EventGate::new();
        let stopped = Arc::new(AtomicBool::new(false));
        let service = AudioService::spawn(
            Box::new(MockBackend::new()),
            gate_connector(Arc::clone(&gate), Arc::clone(&stopped)),
        );
        let updates = service.subscribe();

        wait_for_update(
            &updates,
            Duration::from_secs(2),
            |update| matches!(update, AudioUpdate::Snapshot(snapshot) if snapshot.outputs.len() == 2),
        );

        service.set_device_volume("output-speakers", 0.25);
        service.set_device_mute("input-microphone", true);
        service.set_stream_volume("stream-firefox", 0.8);
        service.move_stream("stream-firefox", "output-headphones");

        wait_for_update(&updates, Duration::from_secs(2), |update| {
            matches!(update, AudioUpdate::Snapshot(snapshot)
                if snapshot.outputs[0].volume == 0.25
                    && snapshot.inputs[0].muted
                    && snapshot.streams[0].volume == 0.8
                    && snapshot.streams[0].device_id == "output-headphones")
        });
        assert_eq!(service.backend_name(), "Mock backend");

        let started = Instant::now();
        drop(service);
        assert!(stopped.load(Ordering::SeqCst));
        assert!(started.elapsed() < Duration::from_secs(1));
    }

    #[test]
    fn reports_command_errors_after_refreshing_snapshot() {
        let gate = EventGate::new();
        let stopped = Arc::new(AtomicBool::new(false));
        let service = AudioService::spawn(
            Box::new(MockBackend::new()),
            gate_connector(Arc::clone(&gate), Arc::clone(&stopped)),
        );
        let updates = service.subscribe();

        wait_for_update(&updates, Duration::from_secs(2), |update| {
            matches!(update, AudioUpdate::Snapshot(_))
        });
        service.set_device_mute("missing-device", true);

        wait_for_update(
            &updates,
            Duration::from_secs(2),
            |update| matches!(update, AudioUpdate::Error(error) if error.contains("missing-device")),
        );
    }

    #[test]
    fn returns_commands_immediately_when_backend_is_blocked() {
        let backend_gate = Arc::new((Mutex::new(false), Condvar::new()));
        let event_gate = EventGate::new();
        let stopped = Arc::new(AtomicBool::new(false));
        let service = AudioService::spawn(
            Box::new(GatedBackend {
                gate: Arc::clone(&backend_gate),
            }),
            gate_connector(Arc::clone(&event_gate), Arc::clone(&stopped)),
        );
        let updates = service.subscribe();

        let started = Instant::now();
        service.set_device_volume("output-speakers", 0.5);
        service.set_stream_mute("stream-firefox", true);
        service.move_stream("stream-firefox", "output-headphones");
        service.set_default_device("output-headphones");
        service.refresh();
        assert!(started.elapsed() < Duration::from_millis(250));

        let (lock, condvar) = &*backend_gate;
        *lock.lock().unwrap_or_else(|poisoned| poisoned.into_inner()) = true;
        condvar.notify_all();

        wait_for_update(&updates, Duration::from_secs(2), |update| {
            matches!(update, AudioUpdate::Snapshot(_))
        });
    }

    #[test]
    fn worker_refreshes_on_events_and_reports_snapshot_failures() {
        let calls = Arc::new(AtomicUsize::new(0));
        let backend_calls = Arc::clone(&calls);
        let fail = Arc::new(AtomicBool::new(false));
        let (command_tx, command_rx) = std::sync::mpsc::channel();
        let (update_tx, update_rx) = async_channel::unbounded();
        let stop = Arc::new(AtomicBool::new(false));
        let worker = std::thread::spawn(move || {
            worker_loop(
                Box::new(CountingBackend {
                    list_calls: calls,
                    fail,
                }),
                command_rx,
                update_tx,
                stop,
            );
        });
        let updates = update_rx;

        wait_for_update(&updates, Duration::from_secs(2), |update| {
            matches!(update, AudioUpdate::Snapshot(_))
        });
        command_tx.send(WorkerInput::Event).unwrap();
        wait_for_update(&updates, Duration::from_secs(2), |update| {
            matches!(update, AudioUpdate::Snapshot(_))
        });
        command_tx.send(WorkerInput::Resync).unwrap();
        wait_for_update(&updates, Duration::from_secs(2), |update| {
            matches!(update, AudioUpdate::Snapshot(_))
        });

        command_tx.send(WorkerInput::Shutdown).unwrap();
        worker.join().unwrap();
        assert_eq!(backend_calls.load(Ordering::SeqCst), 3);
    }

    #[test]
    fn worker_reports_backend_failure_and_exits_on_shutdown() {
        let calls = Arc::new(AtomicUsize::new(0));
        let fail = Arc::new(AtomicBool::new(true));
        let (command_tx, command_rx) = std::sync::mpsc::channel();
        let (update_tx, update_rx) = async_channel::unbounded();
        let stop = Arc::new(AtomicBool::new(false));
        let worker = std::thread::spawn(move || {
            worker_loop(
                Box::new(CountingBackend {
                    list_calls: calls,
                    fail,
                }),
                command_rx,
                update_tx,
                stop,
            );
        });

        wait_for_update(
            &update_rx,
            Duration::from_secs(2),
            |update| matches!(update, AudioUpdate::Error(error) if error.contains("backend down")),
        );

        command_tx.send(WorkerInput::Shutdown).unwrap();
        worker.join().unwrap();
    }

    #[test]
    fn event_loop_reconnects_after_listener_failure() {
        let attempts = Arc::new(AtomicUsize::new(0));
        let gate = EventGate::new();
        let stopped = Arc::new(AtomicBool::new(false));
        let connect_attempts = Arc::clone(&attempts);
        let connect_gate = Arc::clone(&gate);
        let connect_stopped = Arc::clone(&stopped);
        let connect_events: EventConnector = Box::new(move || {
            if connect_attempts.fetch_add(1, Ordering::SeqCst) == 0 {
                Ok(Box::new(ErrorListener) as Box<dyn AudioEventListener>)
            } else {
                Ok(Box::new(GateListener {
                    gate: Arc::clone(&connect_gate),
                    stopped: Arc::clone(&connect_stopped),
                }) as Box<dyn AudioEventListener>)
            }
        });
        let (command_tx, command_rx) = std::sync::mpsc::channel();
        let stop = Arc::new(AtomicBool::new(false));
        let event_stop = Arc::clone(&stop);
        let cancel_event = Arc::new(Mutex::new(None));
        let event_cancel = Arc::clone(&cancel_event);
        let event_thread = std::thread::spawn(move || {
            event_loop(connect_events, command_tx, event_stop, event_cancel);
        });

        let first = command_rx.recv_timeout(Duration::from_secs(1)).unwrap();
        assert!(matches!(first, WorkerInput::Resync));
        let second = command_rx.recv_timeout(Duration::from_secs(1)).unwrap();
        assert!(matches!(second, WorkerInput::EventError(_)));
        let third = command_rx.recv_timeout(Duration::from_secs(2)).unwrap();
        assert!(matches!(third, WorkerInput::Resync));

        stop.store(true, Ordering::SeqCst);
        let cancel = cancel_event
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .take()
            .unwrap();
        cancel();
        event_thread.join().unwrap();
        assert_eq!(attempts.load(Ordering::SeqCst), 2);
    }
}

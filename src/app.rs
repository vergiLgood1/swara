use std::time::{Duration, Instant};

use async_channel::Sender;
use gpui::{
    Context, Div, FocusHandle, MouseDownEvent, MouseMoveEvent, MouseUpEvent, Render, Stateful,
    Window, actions, prelude::*,
};

use crate::audio::{
    AudioService, AudioSnapshot, AudioUpdate, DeviceKind, MAX_VOLUME, MIN_VOLUME,
    builtin_device_target,
};
use crate::config::{Accent, AudioHistory, ConfigStore, Preferences, ThemeMode, now_unix_secs};
use crate::dsp::{
    AudioProfile, DSP_SINK_NAME, EQ_BAND_COUNT, FilterChainManager, VisualizerController,
    dsp_is_active,
};
use crate::integration::{IpcCommand, IpcServer, TrayController, ipc_socket_path};
use crate::state::AudioState;
use crate::ui::components::{SliderHandle, SliderHandlers, volume_slider};
use crate::ui::{self, Tab, theme};

actions!(
    swara,
    [
        Quit,
        Refresh,
        NextTab,
        PrevTab,
        ShowPlayback,
        ShowRecording,
        ShowDevices,
        ShowDsp,
        ShowHistory,
        ShowSettings
    ]
);

const VOLUME_STEP: f32 = 0.05;
const DSP_ROUTE_RETRY: Duration = Duration::from_millis(300);
const VISUALIZER_REFRESH: Duration = Duration::from_millis(60);
const THEME_REFRESH: Duration = Duration::from_millis(500);
const BUILTIN_RESET_RETRY: Duration = Duration::from_millis(500);

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SliderTarget {
    Device(String),
    Stream(String),
    Channel { device_id: String, channel: usize },
}

struct ActiveDrag {
    target: SliderTarget,
    handle: SliderHandle,
}

#[derive(Default)]
struct PendingBuiltinReset {
    profile_attempt: Option<(String, Instant)>,
    defaults_attempt: Option<Instant>,
    refresh_attempt: Option<Instant>,
}

pub struct SwaraApp {
    audio: AudioState,
    service: AudioService,
    preferences: Preferences,
    history: AudioHistory,
    store: ConfigStore,
    config_error: Option<String>,
    preferred_restore_attempted: bool,
    pending_builtin_reset: Option<PendingBuiltinReset>,
    active_tab: Tab,
    drag: Option<ActiveDrag>,
    focus_handle: FocusHandle,
    filter_chain: FilterChainManager,
    visualizer: VisualizerController,
    dsp_error: Option<String>,
    dsp_was_active: bool,
    last_dsp_route_attempt: Option<Instant>,
    ipc_server: Option<IpcServer>,
    ipc_error: Option<String>,
    tray: TrayController,
    action_tx: Sender<IpcCommand>,
    scheme_watcher: theme::SchemeWatcher,
}

impl SwaraApp {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let service = AudioService::new();
        let audio = AudioState::new(service.backend_name());
        let updates = service.subscribe();
        let store = ConfigStore::default_location();
        let mut preferences = store.load_preferences();
        preferences.sanitize_dsp();
        let history = store.load_history();
        let filter_chain = FilterChainManager::new(store.directory().to_path_buf());
        let visualizer = VisualizerController::new();
        let scheme_watcher = theme::SchemeWatcher::new();
        let (action_tx, action_rx) = async_channel::unbounded::<IpcCommand>();

        let (ipc_server, ipc_error) = match IpcServer::start(None) {
            Ok(server) => (Some(server), None),
            Err(error) => (None, Some(error.to_string())),
        };
        let mut tray = TrayController::new();
        if preferences.tray_enabled() {
            tray.start(action_tx.clone());
        }

        cx.spawn(async move |this, cx| {
            while let Ok(update) = updates.recv().await {
                let updated = this.update(cx, |app, cx| {
                    let snapshot = match &update {
                        AudioUpdate::Snapshot(snapshot) => Some(snapshot.clone()),
                        AudioUpdate::Error(_) => None,
                    };
                    app.audio.apply_update(update);
                    if let Some(snapshot) = snapshot {
                        app.record_history(&snapshot);
                        app.reconcile_preferred_devices();
                        app.after_audio_snapshot();
                    }
                    cx.notify();
                });
                if updated.is_err() {
                    break;
                }
            }
        })
        .detach();

        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(VISUALIZER_REFRESH).await;
                let updated = this.update(cx, |app, cx| {
                    app.maintain_dsp_route();
                    if app.pending_builtin_reset.is_some() {
                        app.maintain_builtin_reset();
                    }
                    if app.visualizer.is_running() {
                        cx.notify();
                    }
                });
                if updated.is_err() {
                    break;
                }
            }
        })
        .detach();

        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(THEME_REFRESH).await;
                let updated = this.update(cx, |app, cx| {
                    if app.refresh_theme_scheme() {
                        cx.notify();
                    }
                });
                if updated.is_err() {
                    break;
                }
            }
        })
        .detach();

        if let Some(server) = &ipc_server {
            let requests = server.subscribe();
            cx.spawn(async move |this, cx| {
                while let Ok(request) = requests.recv().await {
                    let reply = this
                        .update(cx, |app, cx| app.handle_command(request.command, cx))
                        .unwrap_or_else(|_| "error: Swara is shutting down".to_string());
                    let _ = request.reply.send(reply);
                }
            })
            .detach();
        }

        cx.spawn(async move |this, cx| {
            while let Ok(command) = action_rx.recv().await {
                let updated = this.update(cx, |app, cx| {
                    let _ = app.handle_command(command, cx);
                });
                if updated.is_err() {
                    break;
                }
            }
        })
        .detach();

        let app = Self {
            audio,
            service,
            preferences,
            history,
            store,
            config_error: None,
            preferred_restore_attempted: false,
            pending_builtin_reset: None,
            active_tab: Tab::Playback,
            drag: None,
            focus_handle: cx.focus_handle(),
            filter_chain,
            visualizer,
            dsp_error: None,
            dsp_was_active: false,
            last_dsp_route_attempt: None,
            ipc_server,
            ipc_error,
            tray,
            action_tx,
            scheme_watcher,
        };
        app.apply_theme();
        app
    }

    pub fn focus_handle(&self) -> &FocusHandle {
        &self.focus_handle
    }

    pub fn focus(&self, window: &mut Window, cx: &mut Context<Self>) {
        self.focus_handle.focus(window, cx);
    }

    pub fn audio(&self) -> &AudioState {
        &self.audio
    }

    pub fn refresh_audio(&mut self, cx: &mut Context<Self>) {
        self.service.refresh();
        self.refresh_theme_scheme();
        cx.notify();
    }

    pub fn preferences(&self) -> &Preferences {
        &self.preferences
    }

    pub fn history(&self) -> &AudioHistory {
        &self.history
    }

    pub fn config_error(&self) -> Option<&str> {
        self.config_error.as_deref()
    }

    pub fn dsp_error(&self) -> Option<&str> {
        self.dsp_error.as_deref()
    }

    pub fn ipc_error(&self) -> Option<&str> {
        self.ipc_error.as_deref()
    }

    pub fn ipc_socket(&self) -> std::path::PathBuf {
        self.ipc_server
            .as_ref()
            .map(|server| server.socket_path().to_path_buf())
            .unwrap_or_else(ipc_socket_path)
    }

    pub fn tray_error(&self) -> Option<&str> {
        self.tray.last_error()
    }

    pub fn tray_running(&self) -> bool {
        self.tray.is_running()
    }

    pub fn dsp_running(&self) -> bool {
        self.filter_chain.is_running()
    }

    pub fn visualizer_bands(&self) -> Vec<f32> {
        self.visualizer.bands()
    }

    pub fn caelestia_scheme(&self) -> Option<&theme::CaelestiaScheme> {
        self.scheme_watcher.scheme()
    }

    fn apply_theme(&self) {
        let fallback_accent = self.preferences.accent().color();
        let palette = match self.preferences.theme_mode() {
            ThemeMode::Swara => theme::Palette::builtin(fallback_accent),
            ThemeMode::Caelestia => self
                .scheme_watcher
                .scheme()
                .map(|scheme| theme::Palette::from_caelestia(scheme, fallback_accent))
                .unwrap_or_else(|| theme::Palette::builtin(fallback_accent)),
        };
        theme::set_palette(palette);
    }

    fn refresh_theme_scheme(&mut self) -> bool {
        if !self.scheme_watcher.refresh() {
            return false;
        }
        if self.preferences.theme_mode() == ThemeMode::Caelestia {
            self.apply_theme();
            true
        } else {
            false
        }
    }

    fn record_history(&mut self, snapshot: &AudioSnapshot) {
        if self.history.record_snapshot(snapshot, now_unix_secs()) {
            self.save_history();
        }
    }

    fn save_history(&mut self) {
        if let Err(error) = self.store.save_history(&self.history) {
            self.config_error = Some(error.to_string());
        }
    }

    fn reconcile_preferred_devices(&mut self) {
        if self.preferred_restore_attempted || !self.preferences.restore_preferred_devices() {
            return;
        }
        let mut all_present = true;
        for kind in [DeviceKind::Output, DeviceKind::Input] {
            let Some(preferred_id) = self.preferences.preferred_device(kind) else {
                continue;
            };
            let Some(device) = self.audio.device(preferred_id) else {
                all_present = false;
                continue;
            };
            if device.kind == kind && !device.is_default {
                self.audio.apply_default_device(preferred_id);
                self.service.set_default_device(preferred_id);
            }
        }
        if all_present {
            self.preferred_restore_attempted = true;
        }
    }

    fn after_audio_snapshot(&mut self) {
        if self.pending_builtin_reset.is_some() {
            self.try_apply_builtin_defaults(Instant::now());
        }
        if self.pending_builtin_reset.is_none() {
            self.sync_dsp();
            self.sync_visualizer();
        }
    }

    fn maintain_builtin_reset(&mut self) {
        let now = Instant::now();
        if self.try_apply_builtin_defaults(now) {
            self.sync_dsp();
            self.sync_visualizer();
            return;
        }
        let should_refresh = self.pending_builtin_reset.as_ref().is_some_and(|pending| {
            pending
                .refresh_attempt
                .is_none_or(|attempt| now.duration_since(attempt) >= BUILTIN_RESET_RETRY)
        });
        if should_refresh {
            if let Some(pending) = &mut self.pending_builtin_reset {
                pending.refresh_attempt = Some(now);
            }
            self.service.refresh();
        }
    }

    fn try_apply_builtin_defaults(&mut self, now: Instant) -> bool {
        let Some(target) = builtin_device_target(
            self.audio.outputs(),
            self.audio.inputs(),
            self.audio.cards(),
        ) else {
            self.pending_builtin_reset = None;
            return true;
        };
        if let Some(profile) = target.profile.as_deref() {
            let active_profile = self
                .audio
                .card(&target.card_id)
                .and_then(|card| card.active_profile.as_deref());
            if active_profile != Some(profile) {
                let should_send = self
                    .pending_builtin_reset
                    .as_ref()
                    .and_then(|pending| pending.profile_attempt.as_ref())
                    .is_none_or(|(attempted_profile, attempted_at)| {
                        attempted_profile != profile
                            || now.duration_since(*attempted_at) >= BUILTIN_RESET_RETRY
                    });
                if should_send {
                    self.service.set_card_profile(&target.card_id, profile);
                    let pending = self
                        .pending_builtin_reset
                        .get_or_insert_with(PendingBuiltinReset::default);
                    pending.profile_attempt = Some((profile.to_owned(), now));
                }
                return false;
            }
        }

        let output_id = target.output_id.as_deref();
        let input_id = target.input_id.as_deref();
        let output_needs_default = output_id.is_some_and(|id| {
            !self
                .audio
                .outputs()
                .iter()
                .any(|device| device.id == id && device.is_default)
        });
        let input_needs_default = input_id.is_some_and(|id| {
            !self
                .audio
                .inputs()
                .iter()
                .any(|device| device.id == id && device.is_default)
        });
        if output_needs_default || input_needs_default {
            let should_send = self
                .pending_builtin_reset
                .as_ref()
                .and_then(|pending| pending.defaults_attempt)
                .is_none_or(|attempted_at| now.duration_since(attempted_at) >= BUILTIN_RESET_RETRY);
            if should_send {
                if output_needs_default && let Some(output_id) = output_id {
                    self.service.set_default_device(output_id);
                }
                if input_needs_default && let Some(input_id) = input_id {
                    self.service.set_default_device(input_id);
                }
                let pending = self
                    .pending_builtin_reset
                    .get_or_insert_with(PendingBuiltinReset::default);
                pending.defaults_attempt = Some(now);
            }
            return false;
        }
        if target.profile.is_some() && (output_id.is_none() || input_id.is_none()) {
            return false;
        }

        self.pending_builtin_reset = None;
        true
    }

    fn begin_builtin_reset(&mut self) {
        self.pending_builtin_reset = Some(PendingBuiltinReset::default());
        if self.try_apply_builtin_defaults(Instant::now()) {
            self.sync_dsp();
            self.sync_visualizer();
        }
    }

    fn default_output_id(&self) -> Option<String> {
        self.audio
            .outputs()
            .iter()
            .find(|device| device.is_default)
            .or_else(|| self.audio.outputs().first())
            .map(|device| device.id.clone())
    }

    fn sync_dsp(&mut self) {
        let target = self.default_output_id();
        let equalizer = self.preferences.equalizer().clone();
        let effects = self.preferences.effects().clone();
        let active = dsp_is_active(&equalizer, &effects);

        if !active && self.dsp_was_active {
            if let Some(target) = target.as_deref() {
                let streams = self
                    .audio
                    .playback_streams()
                    .iter()
                    .filter(|stream| stream.device_id == DSP_SINK_NAME)
                    .map(|stream| stream.id.clone())
                    .collect::<Vec<_>>();
                for stream_id in streams {
                    self.service.move_stream(&stream_id, target);
                }
                if !self.audio.outputs().iter().any(|device| device.is_default) {
                    self.audio.apply_default_device(target);
                    self.service.set_default_device(target);
                }
            }
            self.last_dsp_route_attempt = None;
        }

        match self
            .filter_chain
            .apply(&equalizer, &effects, target.as_deref())
        {
            Ok(true) => {
                self.dsp_error = None;
                self.dsp_was_active = true;
                self.maintain_dsp_route();
            }
            Ok(false) => {
                self.dsp_error = None;
                self.dsp_was_active = false;
                self.last_dsp_route_attempt = None;
            }
            Err(error) => {
                self.dsp_error = Some(error.to_string());
            }
        }
    }

    fn maintain_dsp_route(&mut self) {
        if !self.dsp_was_active || !self.filter_chain.is_running() {
            return;
        }
        let now = Instant::now();
        if self
            .last_dsp_route_attempt
            .is_some_and(|attempt| now.duration_since(attempt) < DSP_ROUTE_RETRY)
        {
            return;
        }
        let Some(target) = self.default_output_id() else {
            return;
        };
        let pending = self
            .audio
            .playback_streams()
            .iter()
            .filter(|stream| stream.device_id == target && stream.device_id != DSP_SINK_NAME)
            .map(|stream| stream.id.clone())
            .collect::<Vec<_>>();
        if pending.is_empty() {
            return;
        }
        self.last_dsp_route_attempt = Some(now);
        for stream_id in pending {
            self.service.move_stream(&stream_id, DSP_SINK_NAME);
        }
    }

    fn sync_visualizer(&mut self) {
        let should_capture = self.active_tab == Tab::Dsp && self.preferences.visualizer_enabled();
        if should_capture {
            let target = self.default_output_id();
            self.visualizer.set_sink(target.as_deref());
        } else {
            self.visualizer.stop();
        }
    }

    fn save_preferences(&mut self) {
        if let Err(error) = self.store.save_preferences(&self.preferences) {
            self.config_error = Some(error.to_string());
        }
    }

    pub fn active_tab(&self) -> Tab {
        self.active_tab
    }

    pub fn set_tab(&mut self, tab: Tab, cx: &mut Context<Self>) {
        if self.active_tab != tab {
            self.active_tab = tab;
            self.sync_visualizer();
            cx.notify();
        }
    }

    fn next_tab(&mut self, _: &NextTab, _: &mut Window, cx: &mut Context<Self>) {
        self.set_tab(self.active_tab.next(), cx);
    }

    fn previous_tab(&mut self, _: &PrevTab, _: &mut Window, cx: &mut Context<Self>) {
        self.set_tab(self.active_tab.previous(), cx);
    }

    fn show_playback(&mut self, _: &ShowPlayback, _: &mut Window, cx: &mut Context<Self>) {
        self.set_tab(Tab::Playback, cx);
    }

    fn show_recording(&mut self, _: &ShowRecording, _: &mut Window, cx: &mut Context<Self>) {
        self.set_tab(Tab::Recording, cx);
    }

    fn show_devices(&mut self, _: &ShowDevices, _: &mut Window, cx: &mut Context<Self>) {
        self.set_tab(Tab::Devices, cx);
    }

    fn show_dsp(&mut self, _: &ShowDsp, _: &mut Window, cx: &mut Context<Self>) {
        self.set_tab(Tab::Dsp, cx);
    }

    fn show_history(&mut self, _: &ShowHistory, _: &mut Window, cx: &mut Context<Self>) {
        self.set_tab(Tab::History, cx);
    }

    fn show_settings(&mut self, _: &ShowSettings, _: &mut Window, cx: &mut Context<Self>) {
        self.set_tab(Tab::Settings, cx);
    }

    fn refresh_from_shortcut(&mut self, _: &Refresh, _: &mut Window, cx: &mut Context<Self>) {
        self.refresh_audio(cx);
    }

    pub fn set_accent(&mut self, accent: Accent, cx: &mut Context<Self>) {
        if self.preferences.accent() != accent {
            self.preferences.set_accent(accent);
            self.apply_theme();
            self.save_preferences();
            cx.notify();
        }
    }

    pub fn set_theme_mode(&mut self, mode: ThemeMode, cx: &mut Context<Self>) {
        if self.preferences.theme_mode() != mode {
            self.preferences.set_theme_mode(mode);
            if mode == ThemeMode::Caelestia {
                self.scheme_watcher.refresh();
            }
            self.apply_theme();
            self.save_preferences();
            cx.notify();
        }
    }

    pub fn set_restore_preferred_devices(&mut self, enabled: bool, cx: &mut Context<Self>) {
        if self.preferences.restore_preferred_devices() != enabled {
            self.preferences.set_restore_preferred_devices(enabled);
            self.preferred_restore_attempted = false;
            self.save_preferences();
            cx.notify();
        }
    }

    pub fn set_tray_enabled(&mut self, enabled: bool, cx: &mut Context<Self>) {
        if self.preferences.tray_enabled() != enabled {
            self.preferences.set_tray_enabled(enabled);
            if enabled {
                self.tray.start(self.action_tx.clone());
            } else {
                self.tray.stop();
            }
            self.save_preferences();
            cx.notify();
        }
    }

    pub fn set_visualizer_enabled(&mut self, enabled: bool, cx: &mut Context<Self>) {
        if self.preferences.visualizer_enabled() != enabled {
            self.preferences.set_visualizer_enabled(enabled);
            self.sync_visualizer();
            self.save_preferences();
            cx.notify();
        }
    }

    pub fn set_audio_profile(&mut self, profile: AudioProfile, cx: &mut Context<Self>) {
        self.preferences.apply_audio_profile(profile);
        self.save_preferences();
        self.sync_dsp();
        cx.notify();
    }

    pub fn set_dsp_enabled(&mut self, enabled: bool, cx: &mut Context<Self>) {
        self.preferences.equalizer_mut().enabled = enabled;
        self.preferences.effects_mut().enabled = enabled;
        self.save_preferences();
        self.sync_dsp();
        cx.notify();
    }

    pub fn set_eq_band(&mut self, band: usize, gain_db: f32, cx: &mut Context<Self>) {
        if band < EQ_BAND_COUNT {
            self.preferences
                .equalizer_mut()
                .set_band_gain(band, gain_db);
            self.save_preferences();
            self.sync_dsp();
            cx.notify();
        }
    }

    pub fn reset_device_memory(&mut self, cx: &mut Context<Self>) {
        self.preferences.clear_preferred_devices();
        self.history = AudioHistory::default();
        self.preferred_restore_attempted = false;
        self.save_preferences();
        self.save_history();
        self.begin_builtin_reset();
        cx.notify();
    }

    pub fn reset_all_settings(&mut self, cx: &mut Context<Self>) {
        self.preferences = Preferences::default();
        self.history = AudioHistory::default();
        self.preferred_restore_attempted = false;
        self.config_error = None;
        self.apply_theme();
        if self.preferences.tray_enabled() {
            self.tray.start(self.action_tx.clone());
        } else {
            self.tray.stop();
        }
        self.save_preferences();
        self.save_history();
        self.begin_builtin_reset();
        cx.notify();
    }

    pub fn reset_equalizer(&mut self, cx: &mut Context<Self>) {
        self.preferences.equalizer_mut().reset();
        *self.preferences.effects_mut() = crate::dsp::EffectsSettings::default();
        self.preferences.set_active_profile(AudioProfile::Flat);
        self.save_preferences();
        self.sync_dsp();
        cx.notify();
    }

    pub fn set_bass_boost(&mut self, gain_db: f32, cx: &mut Context<Self>) {
        self.preferences.effects_mut().set_bass_boost(gain_db);
        self.save_preferences();
        self.sync_dsp();
        cx.notify();
    }

    pub fn set_clarity(&mut self, gain_db: f32, cx: &mut Context<Self>) {
        self.preferences.effects_mut().set_clarity(gain_db);
        self.save_preferences();
        self.sync_dsp();
        cx.notify();
    }

    pub fn toggle_device_mute(&mut self, device_id: &str, cx: &mut Context<Self>) {
        if let Some(device) = self.audio.device(device_id) {
            let muted = !device.muted;
            self.audio.apply_device_mute(device_id, muted);
            self.service.set_device_mute(device_id, muted);
            cx.notify();
        }
    }

    pub fn toggle_stream_mute(&mut self, stream_id: &str, cx: &mut Context<Self>) {
        if let Some(stream) = self.audio.stream(stream_id) {
            let muted = !stream.muted;
            self.audio.apply_stream_mute(stream_id, muted);
            self.service.set_stream_mute(stream_id, muted);
            cx.notify();
        }
    }

    pub fn set_default_device(&mut self, device_id: &str, cx: &mut Context<Self>) {
        if let Some(kind) = self.audio.device(device_id).map(|device| device.kind) {
            self.preferences.set_preferred_device(kind, Some(device_id));
            self.preferred_restore_attempted = true;
            self.save_preferences();
        }
        self.audio.apply_default_device(device_id);
        self.service.set_default_device(device_id);
        self.sync_dsp();
        cx.notify();
    }

    pub fn set_card_profile(&mut self, card_id: &str, profile_name: &str, cx: &mut Context<Self>) {
        self.audio.apply_card_profile(card_id, profile_name);
        self.service.set_card_profile(card_id, profile_name);
        cx.notify();
    }

    pub fn set_device_channel_volumes(
        &mut self,
        device_id: &str,
        volumes: &[f32],
        cx: &mut Context<Self>,
    ) {
        self.audio.apply_device_channel_volumes(device_id, volumes);
        self.service.set_device_channel_volumes(device_id, volumes);
        cx.notify();
    }

    pub fn route_stream(&mut self, stream_id: &str, output_id: &str, cx: &mut Context<Self>) {
        self.audio.apply_move_stream(stream_id, output_id);
        self.service.move_stream(stream_id, output_id);
        cx.notify();
    }

    fn handle_command(&mut self, command: IpcCommand, cx: &mut Context<Self>) -> String {
        match command {
            IpcCommand::Status => self.status_text(),
            IpcCommand::Show => {
                if let Some(handle) = cx.windows().into_iter().next() {
                    let _ = handle.update(cx, |_, window, _| {
                        window.activate_window();
                    });
                }
                cx.activate(true);
                "shown".to_string()
            }
            IpcCommand::Quit => {
                cx.quit();
                "quitting".to_string()
            }
            IpcCommand::ToggleMute => {
                let Some(device_id) = self.default_output_id() else {
                    return "error: no output device".to_string();
                };
                self.toggle_device_mute(&device_id, cx);
                let muted = self
                    .audio
                    .device(&device_id)
                    .is_some_and(|device| device.muted);
                format!("muted: {muted}")
            }
            IpcCommand::VolumeUp => self.adjust_default_volume(VOLUME_STEP, cx),
            IpcCommand::VolumeDown => self.adjust_default_volume(-VOLUME_STEP, cx),
            IpcCommand::OutputList => self.output_list_text(),
            IpcCommand::OutputSet { device_id } => {
                if !self
                    .audio
                    .outputs()
                    .iter()
                    .any(|device| device.id == device_id)
                {
                    return format!("error: unknown output: {device_id}");
                }
                self.set_default_device(&device_id, cx);
                format!("default output: {device_id}")
            }
            IpcCommand::ProfileSet { profile } => {
                let Some(profile) = AudioProfile::parse(&profile) else {
                    return format!("error: unknown profile: {profile}");
                };
                self.set_audio_profile(profile, cx);
                format!("profile: {}", profile.label())
            }
            IpcCommand::ProfileNext => {
                let profile = self.preferences.active_profile().next();
                self.set_audio_profile(profile, cx);
                format!("profile: {}", profile.label())
            }
            IpcCommand::DspSet { enabled } => {
                self.set_dsp_enabled(enabled, cx);
                format!("dsp: {}", if enabled { "on" } else { "off" })
            }
            IpcCommand::EqSet { band, gain_db } => {
                if band >= EQ_BAND_COUNT {
                    return format!("error: equalizer band out of range: {band}");
                }
                if !gain_db.is_finite() {
                    return "error: invalid gain".to_string();
                }
                self.set_eq_band(band, gain_db, cx);
                let gain = self
                    .preferences
                    .equalizer()
                    .gain_db(band)
                    .unwrap_or_default();
                format!("eq band {band}: {gain:.1} dB")
            }
            IpcCommand::EffectsBass { gain_db } => {
                if !gain_db.is_finite() {
                    return "error: invalid gain".to_string();
                }
                self.set_bass_boost(gain_db, cx);
                format!(
                    "bass boost: {:.1} dB",
                    self.preferences.effects().bass_boost_db()
                )
            }
            IpcCommand::EffectsClarity { gain_db } => {
                if !gain_db.is_finite() {
                    return "error: invalid gain".to_string();
                }
                self.set_clarity(gain_db, cx);
                format!("clarity: {:.1} dB", self.preferences.effects().clarity_db())
            }
            IpcCommand::History => self.history_text(),
            IpcCommand::ResetDevices => {
                self.reset_device_memory(cx);
                "reset: device memory".to_string()
            }
            IpcCommand::ResetAll => {
                self.reset_all_settings(cx);
                "reset: all settings".to_string()
            }
        }
    }

    fn adjust_default_volume(&mut self, delta: f32, cx: &mut Context<Self>) -> String {
        let Some(device_id) = self.default_output_id() else {
            return "error: no output device".to_string();
        };
        let Some(current) = self.audio.device(&device_id).map(|device| device.volume) else {
            return "error: no output device".to_string();
        };
        let volume = ((current + delta).clamp(MIN_VOLUME, MAX_VOLUME) * 100.0).round() / 100.0;
        self.audio.apply_device_volume(&device_id, volume);
        self.service.set_device_volume(&device_id, volume);
        cx.notify();
        format!("volume: {:.0}%", volume * 100.0)
    }

    fn status_text(&self) -> String {
        let output = self.audio.outputs().iter().find(|device| device.is_default);
        let output_name = output
            .map(|device| device.name.clone())
            .unwrap_or_else(|| "none".to_string());
        let volume = output.map(|device| device.volume * 100.0).unwrap_or(0.0);
        let muted = output.is_some_and(|device| device.muted);
        format!(
            "profile: {} | dsp: {} | output: {} | volume: {:.0}% | muted: {} | streams: {}",
            self.preferences.active_profile().label(),
            if self.dsp_running() { "on" } else { "off" },
            output_name,
            volume,
            muted,
            self.audio.playback_streams().len()
        )
    }

    fn output_list_text(&self) -> String {
        let mut lines = Vec::new();
        for device in self.audio.outputs() {
            let marker = if device.is_default { "*" } else { " " };
            lines.push(format!(
                "{marker} {} ({}) {:.0}%{}",
                device.id,
                device.name,
                device.volume * 100.0,
                if device.muted { " [muted]" } else { "" }
            ));
        }
        if lines.is_empty() {
            "no output devices".to_string()
        } else {
            lines.join("\n")
        }
    }

    fn history_text(&self) -> String {
        let mut lines = Vec::new();
        lines.push("Devices:".to_string());
        for entry in self.history.recent_devices(None) {
            lines.push(format!(
                "  {} [{}] (seen {})",
                entry.name, entry.id, entry.last_seen_unix_secs
            ));
        }
        lines.push("Streams:".to_string());
        for entry in self.history.recent_streams() {
            lines.push(format!(
                "  {} -> {} (seen {})",
                entry.application_name, entry.device_id, entry.last_seen_unix_secs
            ));
        }
        lines.join("\n")
    }

    pub fn volume_slider_for(
        &self,
        cx: &mut Context<Self>,
        target: SliderTarget,
        value: f32,
        muted: bool,
    ) -> Stateful<Div> {
        let accent = theme::accent();
        let handle = SliderHandle::new();
        let id = match &target {
            SliderTarget::Device(id) => format!("volume-device-{id}"),
            SliderTarget::Stream(id) => format!("volume-stream-{id}"),
            SliderTarget::Channel { device_id, channel } => {
                format!("channel-device-{device_id}-{channel}")
            }
        };

        let down_target = target.clone();
        let down_handle = handle.clone();
        let on_down = cx.listener(
            move |app: &mut SwaraApp,
                  event: &MouseDownEvent,
                  window: &mut Window,
                  cx: &mut Context<SwaraApp>| {
                app.slider_down(down_target.clone(), down_handle.clone(), event, window, cx);
            },
        );

        let move_target = target.clone();
        let on_move = cx.listener(
            move |app: &mut SwaraApp,
                  event: &MouseMoveEvent,
                  window: &mut Window,
                  cx: &mut Context<SwaraApp>| {
                app.slider_move(&move_target, event, window, cx);
            },
        );

        let up_target = target;
        let on_up = cx.listener(
            move |app: &mut SwaraApp,
                  event: &MouseUpEvent,
                  window: &mut Window,
                  cx: &mut Context<SwaraApp>| {
                app.slider_up(&up_target, event, window, cx);
            },
        );

        volume_slider(
            id,
            value,
            accent,
            muted,
            &handle,
            SliderHandlers {
                on_down,
                on_move,
                on_up,
            },
        )
    }

    pub fn channel_slider_for(
        &self,
        cx: &mut Context<Self>,
        device_id: String,
        channel: usize,
        value: f32,
        muted: bool,
    ) -> Stateful<Div> {
        let accent = theme::accent();
        let handle = SliderHandle::new();
        let id = format!("channel-device-{device_id}-{channel}");
        let target = SliderTarget::Channel { device_id, channel };

        let down_target = target.clone();
        let down_handle = handle.clone();
        let on_down = cx.listener(
            move |app: &mut SwaraApp,
                  event: &MouseDownEvent,
                  window: &mut Window,
                  cx: &mut Context<SwaraApp>| {
                app.slider_down(down_target.clone(), down_handle.clone(), event, window, cx);
            },
        );

        let move_target = target.clone();
        let on_move = cx.listener(
            move |app: &mut SwaraApp,
                  event: &MouseMoveEvent,
                  window: &mut Window,
                  cx: &mut Context<SwaraApp>| {
                app.slider_move(&move_target, event, window, cx);
            },
        );

        let up_target = target;
        let on_up = cx.listener(
            move |app: &mut SwaraApp,
                  event: &MouseUpEvent,
                  window: &mut Window,
                  cx: &mut Context<SwaraApp>| {
                app.slider_up(&up_target, event, window, cx);
            },
        );

        volume_slider(
            id,
            value,
            accent,
            muted,
            &handle,
            SliderHandlers {
                on_down,
                on_move,
                on_up,
            },
        )
    }

    fn slider_down(
        &mut self,
        target: SliderTarget,
        handle: SliderHandle,
        event: &MouseDownEvent,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(value) = handle.value_at(event.position.x) else {
            return;
        };
        self.drag = Some(ActiveDrag {
            target: target.clone(),
            handle,
        });
        self.set_volume(&target, value);
        cx.stop_propagation();
        cx.notify();
    }

    fn slider_move(
        &mut self,
        target: &SliderTarget,
        event: &MouseMoveEvent,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(value) = self
            .drag
            .as_ref()
            .filter(|drag| &drag.target == target)
            .and_then(|drag| drag.handle.value_at(event.position.x))
        else {
            return;
        };
        self.set_volume(target, value);
        cx.notify();
    }

    fn slider_up(
        &mut self,
        target: &SliderTarget,
        _event: &MouseUpEvent,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self
            .drag
            .as_ref()
            .is_some_and(|drag| &drag.target == target)
        {
            self.drag = None;
            cx.notify();
        }
    }

    fn set_volume(&mut self, target: &SliderTarget, value: f32) {
        let volume = ((value.clamp(0.0, 1.0) * 100.0).round() / 100.0).clamp(0.0, 1.0);
        match target {
            SliderTarget::Device(device_id) => {
                self.audio.apply_device_volume(device_id, volume);
                self.service.set_device_volume(device_id, volume);
            }
            SliderTarget::Stream(stream_id) => {
                self.audio.apply_stream_volume(stream_id, volume);
                self.service.set_stream_volume(stream_id, volume);
            }
            SliderTarget::Channel { device_id, channel } => {
                let Some(device) = self.audio.device(device_id) else {
                    return;
                };
                let mut volumes = if device.channel_volumes.is_empty() {
                    vec![device.volume; device.channels.max(1) as usize]
                } else {
                    device.channel_volumes.clone()
                };
                while volumes.len() <= *channel {
                    volumes.push(device.volume);
                }
                volumes[*channel] = volume;
                self.audio.apply_device_channel_volumes(device_id, &volumes);
                self.service.set_device_channel_volumes(device_id, &volumes);
            }
        }
    }
}

impl Render for SwaraApp {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ui::shell::render(self, cx)
            .track_focus(&self.focus_handle)
            .key_context("Swara")
            .on_action(cx.listener(Self::refresh_from_shortcut))
            .on_action(cx.listener(Self::next_tab))
            .on_action(cx.listener(Self::previous_tab))
            .on_action(cx.listener(Self::show_playback))
            .on_action(cx.listener(Self::show_recording))
            .on_action(cx.listener(Self::show_devices))
            .on_action(cx.listener(Self::show_dsp))
            .on_action(cx.listener(Self::show_history))
            .on_action(cx.listener(Self::show_settings))
    }
}

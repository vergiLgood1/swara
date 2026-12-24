use gpui::{
    Context, Div, FocusHandle, MouseDownEvent, MouseMoveEvent, MouseUpEvent, Render, Stateful,
    Window, actions, prelude::*,
};

use crate::audio::AudioService;
use crate::config::{Accent, Preferences};
use crate::state::AudioState;
use crate::ui::components::{SliderHandle, SliderHandlers, volume_slider};
use crate::ui::{self, Tab};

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
        ShowSettings
    ]
);

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SliderTarget {
    Device(String),
    Stream(String),
}

struct ActiveDrag {
    target: SliderTarget,
    handle: SliderHandle,
}

pub struct SwaraApp {
    audio: AudioState,
    service: AudioService,
    preferences: Preferences,
    active_tab: Tab,
    drag: Option<ActiveDrag>,
    focus_handle: FocusHandle,
}

impl SwaraApp {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let service = AudioService::new();
        let audio = AudioState::new(service.backend_name());
        let updates = service.subscribe();

        cx.spawn(async move |this, cx| {
            while let Ok(update) = updates.recv().await {
                let updated = this.update(cx, |app, cx| {
                    app.audio.apply_update(update);
                    cx.notify();
                });
                if updated.is_err() {
                    break;
                }
            }
        })
        .detach();

        Self {
            audio,
            service,
            preferences: Preferences::default(),
            active_tab: Tab::Playback,
            drag: None,
            focus_handle: cx.focus_handle(),
        }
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
        cx.notify();
    }

    pub fn preferences(&self) -> &Preferences {
        &self.preferences
    }

    pub fn active_tab(&self) -> Tab {
        self.active_tab
    }

    pub fn set_tab(&mut self, tab: Tab, cx: &mut Context<Self>) {
        if self.active_tab != tab {
            self.active_tab = tab;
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

    fn show_settings(&mut self, _: &ShowSettings, _: &mut Window, cx: &mut Context<Self>) {
        self.set_tab(Tab::Settings, cx);
    }

    fn refresh_from_shortcut(&mut self, _: &Refresh, _: &mut Window, cx: &mut Context<Self>) {
        self.refresh_audio(cx);
    }

    pub fn set_accent(&mut self, accent: Accent, cx: &mut Context<Self>) {
        if self.preferences.accent() != accent {
            self.preferences.set_accent(accent);
            cx.notify();
        }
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
        self.audio.apply_default_device(device_id);
        self.service.set_default_device(device_id);
        cx.notify();
    }

    pub fn route_stream(&mut self, stream_id: &str, output_id: &str, cx: &mut Context<Self>) {
        self.audio.apply_move_stream(stream_id, output_id);
        self.service.move_stream(stream_id, output_id);
        cx.notify();
    }

    pub fn volume_slider_for(
        &self,
        cx: &mut Context<Self>,
        target: SliderTarget,
        value: f32,
        muted: bool,
    ) -> Stateful<Div> {
        let accent = self.preferences.accent().color();
        let handle = SliderHandle::new();
        let id = match &target {
            SliderTarget::Device(id) => format!("volume-device-{id}"),
            SliderTarget::Stream(id) => format!("volume-stream-{id}"),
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
            .on_action(cx.listener(Self::show_settings))
    }
}

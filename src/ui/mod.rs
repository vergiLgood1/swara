pub mod components;
mod controls;
pub mod devices;
pub mod dsp;
pub mod history;
pub mod playback;
pub mod recording;
pub mod settings;
pub mod shell;
pub mod theme;

use gpui::{Div, FontWeight, Rgba, div, prelude::*, px};

use crate::state::AudioState;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tab {
    Playback,
    Recording,
    Devices,
    Dsp,
    History,
    Settings,
}

impl Tab {
    pub const ALL: [Tab; 6] = [
        Self::Playback,
        Self::Recording,
        Self::Devices,
        Self::Dsp,
        Self::History,
        Self::Settings,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Playback => "Playback",
            Self::Recording => "Recording",
            Self::Devices => "Devices",
            Self::Dsp => "DSP & EQ",
            Self::History => "History",
            Self::Settings => "Settings",
        }
    }

    pub fn icon(self) -> &'static str {
        match self {
            Self::Playback => "icons/playback.svg",
            Self::Recording => "icons/recording.svg",
            Self::Devices => "icons/devices.svg",
            Self::Dsp => "icons/dsp.svg",
            Self::History => "icons/history.svg",
            Self::Settings => "icons/settings.svg",
        }
    }

    pub fn next(self) -> Self {
        match self {
            Self::Playback => Self::Recording,
            Self::Recording => Self::Devices,
            Self::Devices => Self::Dsp,
            Self::Dsp => Self::History,
            Self::History => Self::Settings,
            Self::Settings => Self::Playback,
        }
    }

    pub fn previous(self) -> Self {
        match self {
            Self::Playback => Self::Settings,
            Self::Recording => Self::Playback,
            Self::Devices => Self::Recording,
            Self::Dsp => Self::Devices,
            Self::History => Self::Dsp,
            Self::Settings => Self::History,
        }
    }
}

pub fn page_header(title: &'static str, subtitle: &'static str) -> Div {
    div()
        .flex()
        .flex_col()
        .gap(px(4.0))
        .child(
            div()
                .text_size(px(24.0))
                .font_weight(FontWeight::BOLD)
                .child(title),
        )
        .child(
            div()
                .text_size(px(13.0))
                .text_color(theme::text_muted())
                .child(subtitle),
        )
}

pub fn section_title(title: &'static str, detail: Option<String>) -> Div {
    div()
        .flex()
        .items_center()
        .gap(px(8.0))
        .child(
            div()
                .text_size(px(12.0))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(theme::text_muted())
                .child(title),
        )
        .when_some(detail, |element, detail| {
            element.child(
                div()
                    .text_size(px(11.0))
                    .text_color(theme::text_faint())
                    .child(detail),
            )
        })
}

pub fn empty_state(message: &'static str) -> Div {
    div()
        .flex()
        .items_center()
        .justify_center()
        .p(px(24.0))
        .rounded(px(16.0))
        .bg(theme::surface())
        .border_1()
        .border_color(theme::border())
        .text_size(px(13.0))
        .text_color(theme::text_muted())
        .child(message)
}

pub fn audio_placeholder(audio: &AudioState) -> Option<Div> {
    if audio.is_loading() {
        Some(connection_state(
            "Connecting to audio server",
            "Loading devices, streams, and routing information…",
            theme::text_faint(),
        ))
    } else if audio.is_unavailable() {
        Some(connection_state(
            "Audio server unavailable",
            "Start PipeWire and pipewire-pulse, then choose Retry above.",
            theme::danger(),
        ))
    } else {
        None
    }
}

fn connection_state(title: &'static str, detail: &'static str, color: Rgba) -> Div {
    div()
        .flex()
        .items_center()
        .gap(px(14.0))
        .p(px(20.0))
        .rounded(px(16.0))
        .bg(theme::surface())
        .border_1()
        .border_color(theme::border())
        .child(div().size(px(10.0)).rounded_full().bg(color))
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(3.0))
                .child(
                    div()
                        .text_size(px(14.0))
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(title),
                )
                .child(
                    div()
                        .text_size(px(12.0))
                        .text_color(theme::text_muted())
                        .child(detail),
                ),
        )
}

#[cfg(test)]
mod tests {
    use super::Tab;

    #[test]
    fn tabs_cycle_in_both_directions() {
        let mut tab = Tab::Playback;
        for expected in [
            Tab::Recording,
            Tab::Devices,
            Tab::Dsp,
            Tab::History,
            Tab::Settings,
            Tab::Playback,
        ] {
            tab = tab.next();
            assert_eq!(tab, expected);
        }
        for expected in [
            Tab::Settings,
            Tab::History,
            Tab::Dsp,
            Tab::Devices,
            Tab::Recording,
            Tab::Playback,
        ] {
            tab = tab.previous();
            assert_eq!(tab, expected);
        }
    }
}

pub mod components;
mod controls;
pub mod devices;
pub mod playback;
pub mod recording;
pub mod settings;
pub mod shell;
pub mod theme;

use gpui::{Div, FontWeight, div, prelude::*, px};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tab {
    Playback,
    Recording,
    Devices,
    Settings,
}

impl Tab {
    pub const ALL: [Tab; 4] = [
        Self::Playback,
        Self::Recording,
        Self::Devices,
        Self::Settings,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Playback => "Playback",
            Self::Recording => "Recording",
            Self::Devices => "Devices",
            Self::Settings => "Settings",
        }
    }

    pub fn icon(self) -> &'static str {
        match self {
            Self::Playback => "icons/playback.svg",
            Self::Recording => "icons/recording.svg",
            Self::Devices => "icons/devices.svg",
            Self::Settings => "icons/settings.svg",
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

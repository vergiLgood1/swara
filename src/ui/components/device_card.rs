use gpui::{Div, FontWeight, IntoElement, Rgba, div, prelude::*, px, svg};

use crate::audio::{AudioDevice, DeviceKind};
use crate::ui::theme;

pub fn device_card(
    device: &AudioDevice,
    accent: Rgba,
    slider: impl IntoElement,
    mute: impl IntoElement,
    default_control: impl IntoElement,
    extra: impl IntoElement,
) -> Div {
    let icon_path = match device.kind {
        DeviceKind::Output => "icons/volume.svg",
        DeviceKind::Input => "icons/recording.svg",
    };
    let icon_tint = if device.muted {
        theme::text_faint()
    } else {
        accent
    };

    div()
        .flex()
        .flex_col()
        .gap(px(16.0))
        .p(px(18.0))
        .rounded(px(16.0))
        .bg(theme::surface())
        .border_1()
        .border_color(theme::border())
        .shadow_sm()
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(12.0))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_center()
                        .size(px(38.0))
                        .rounded(px(11.0))
                        .bg(accent.opacity(0.13))
                        .child(svg().path(icon_path).size(px(18.0)).text_color(icon_tint)),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(2.0))
                        .flex_1()
                        .min_w(px(0.0))
                        .child(
                            div()
                                .text_size(px(15.0))
                                .font_weight(FontWeight::SEMIBOLD)
                                .child(device.name.clone()),
                        )
                        .child(
                            div()
                                .text_size(px(12.0))
                                .text_color(theme::text_muted())
                                .child(format!("{} · {} ch", device.description, device.channels)),
                        ),
                )
                .child(default_control),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(12.0))
                .child(slider)
                .child(
                    div()
                        .w(px(44.0))
                        .text_right()
                        .text_size(px(13.0))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(if device.muted {
                            theme::text_faint()
                        } else {
                            theme::text()
                        })
                        .child(format!("{:.0}%", device.volume * 100.0)),
                )
                .child(mute),
        )
        .child(extra)
}

pub fn default_badge(accent: Rgba) -> Div {
    div()
        .h(px(26.0))
        .px(px(10.0))
        .flex()
        .items_center()
        .rounded_full()
        .bg(accent.opacity(0.14))
        .text_color(accent)
        .text_size(px(11.0))
        .font_weight(FontWeight::SEMIBOLD)
        .child("Default")
}

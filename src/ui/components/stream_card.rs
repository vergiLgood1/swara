use gpui::{Div, FontWeight, IntoElement, Rgba, div, prelude::*, px};

use crate::audio::AudioStream;
use crate::ui::theme;

pub fn stream_card(
    stream: &AudioStream,
    accent: Rgba,
    slider: impl IntoElement,
    mute: impl IntoElement,
    routing: impl IntoElement,
) -> Div {
    let avatar_letter = stream
        .application_name
        .chars()
        .next()
        .map(|character| character.to_uppercase().to_string())
        .unwrap_or_else(|| "?".to_string());
    let media_name = stream
        .media_name
        .clone()
        .unwrap_or_else(|| "Unknown media".to_string());

    div()
        .flex()
        .flex_col()
        .gap(px(14.0))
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
                        .bg(accent.opacity(0.16))
                        .text_color(accent)
                        .text_size(px(16.0))
                        .font_weight(FontWeight::BOLD)
                        .child(avatar_letter),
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
                                .child(stream.application_name.clone()),
                        )
                        .child(
                            div()
                                .text_size(px(12.0))
                                .text_color(theme::text_muted())
                                .child(media_name),
                        ),
                )
                .child(mute),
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
                        .text_color(if stream.muted {
                            theme::text_faint()
                        } else {
                            theme::text()
                        })
                        .child(format!("{:.0}%", stream.volume * 100.0)),
                ),
        )
        .child(routing)
}

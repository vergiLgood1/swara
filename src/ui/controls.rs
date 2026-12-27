use gpui::{ClickEvent, Context, Div, Rgba, Window, div, prelude::*, px};

use crate::app::{SliderTarget, SwaraApp};
use crate::audio::{AudioDevice, AudioStream};
use crate::ui::components::{default_badge, device_card, mute_button, pill_button, stream_card};
use crate::ui::theme;

pub fn device_card_for(
    app: &SwaraApp,
    cx: &mut Context<SwaraApp>,
    device: &AudioDevice,
    accent: Rgba,
) -> Div {
    let slider = app.volume_slider_for(
        cx,
        SliderTarget::Device(device.id.clone()),
        device.volume,
        device.muted,
    );

    let mute_id = device.id.clone();
    let on_mute = cx.listener(
        move |app: &mut SwaraApp, _: &ClickEvent, _: &mut Window, cx: &mut Context<SwaraApp>| {
            app.toggle_device_mute(&mute_id, cx);
        },
    );
    let mute = mute_button(format!("mute-device-{}", device.id), device.muted, on_mute);

    let default_control = if device.is_default {
        default_badge(accent).into_any_element()
    } else {
        let default_id = device.id.clone();
        let on_default = cx.listener(
            move |app: &mut SwaraApp,
                  _: &ClickEvent,
                  _: &mut Window,
                  cx: &mut Context<SwaraApp>| {
                app.set_default_device(&default_id, cx);
            },
        );
        pill_button(
            format!("default-device-{}", device.id),
            "Set default",
            accent,
            on_default,
        )
        .into_any_element()
    };

    let extra = channel_controls(app, cx, device);
    device_card(device, accent, slider, mute, default_control, extra)
}

fn channel_controls(app: &SwaraApp, cx: &mut Context<SwaraApp>, device: &AudioDevice) -> Div {
    if device.channels <= 1 || device.channel_volumes.is_empty() {
        return div();
    }

    let mut rows = div().flex().flex_col().gap(px(8.0)).child(
        div()
            .text_size(px(10.0))
            .font_weight(gpui::FontWeight::SEMIBOLD)
            .text_color(theme::text_faint())
            .child("CHANNEL VOLUMES"),
    );

    for (index, value) in device.channel_volumes.iter().enumerate() {
        let slider = app.channel_slider_for(cx, device.id.clone(), index, *value, device.muted);
        rows = rows.child(
            div()
                .flex()
                .items_center()
                .gap(px(12.0))
                .child(
                    div()
                        .w(px(30.0))
                        .text_size(px(11.0))
                        .font_weight(gpui::FontWeight::SEMIBOLD)
                        .text_color(theme::text_muted())
                        .child(channel_label(index, device.channels)),
                )
                .child(slider)
                .child(
                    div()
                        .w(px(44.0))
                        .text_right()
                        .text_size(px(12.0))
                        .text_color(if device.muted {
                            theme::text_faint()
                        } else {
                            theme::text_muted()
                        })
                        .child(format!("{:.0}%", value * 100.0)),
                ),
        );
    }

    rows
}

fn channel_label(index: usize, channels: u8) -> String {
    if channels == 2 {
        match index {
            0 => "L".to_string(),
            _ => "R".to_string(),
        }
    } else {
        format!("CH{}", index + 1)
    }
}

pub fn stream_card_for(
    app: &SwaraApp,
    cx: &mut Context<SwaraApp>,
    stream: &AudioStream,
    accent: Rgba,
) -> Div {
    let slider = app.volume_slider_for(
        cx,
        SliderTarget::Stream(stream.id.clone()),
        stream.volume,
        stream.muted,
    );

    let mute_id = stream.id.clone();
    let on_mute = cx.listener(
        move |app: &mut SwaraApp, _: &ClickEvent, _: &mut Window, cx: &mut Context<SwaraApp>| {
            app.toggle_stream_mute(&mute_id, cx);
        },
    );
    let mute = mute_button(format!("mute-stream-{}", stream.id), stream.muted, on_mute);

    let outputs = app.audio().outputs();
    let mut routing = div().flex().flex_wrap().items_center().gap(px(8.0)).child(
        div()
            .mr(px(2.0))
            .text_size(px(11.0))
            .font_weight(gpui::FontWeight::SEMIBOLD)
            .text_color(theme::text_faint())
            .child("ROUTE TO"),
    );

    if outputs.is_empty() {
        routing = routing.child(
            div()
                .text_size(px(12.0))
                .text_color(theme::text_faint())
                .child("No output devices available"),
        );
    }

    for output in outputs {
        let is_active = output.id == stream.device_id;
        let stream_id = stream.id.clone();
        let output_id = output.id.clone();
        let chip_accent = accent;
        let on_route = cx.listener(
            move |app: &mut SwaraApp,
                  _: &ClickEvent,
                  _: &mut Window,
                  cx: &mut Context<SwaraApp>| {
                app.route_stream(&stream_id, &output_id, cx);
            },
        );

        let chip = div()
            .id(format!("route-{}-{}", stream.id, output.id))
            .flex()
            .items_center()
            .gap(px(6.0))
            .h(px(28.0))
            .px(px(10.0))
            .rounded(px(8.0))
            .bg(if is_active {
                accent.opacity(0.16)
            } else {
                theme::surface_raised()
            })
            .border_1()
            .border_color(if is_active {
                accent.opacity(0.45)
            } else {
                theme::border()
            })
            .text_color(if is_active {
                accent
            } else {
                theme::text_muted()
            })
            .text_size(px(12.0))
            .font_weight(gpui::FontWeight::MEDIUM)
            .cursor_pointer()
            .hover(move |style| {
                if is_active {
                    style
                } else {
                    style
                        .bg(chip_accent.opacity(0.12))
                        .border_color(chip_accent.opacity(0.4))
                        .text_color(chip_accent)
                }
            })
            .on_click(on_route)
            .child(
                gpui::svg()
                    .path("icons/volume.svg")
                    .size(px(12.0))
                    .text_color(if is_active {
                        accent
                    } else {
                        theme::text_faint()
                    }),
            )
            .child(output.name.clone());

        routing = routing.child(chip);
    }

    stream_card(stream, accent, slider, mute, routing)
}

use gpui::{Context, Div, div, prelude::*, px};

use crate::app::SwaraApp;
use crate::ui::controls::{device_card_for, stream_card_for};
use crate::ui::{empty_state, page_header, section_title};

pub fn render(app: &SwaraApp, cx: &mut Context<SwaraApp>) -> Div {
    let accent = app.preferences().accent().color();
    let outputs = app.audio().outputs();
    let streams = app.audio().playback_streams();

    let mut content = div()
        .flex()
        .flex_col()
        .gap(px(22.0))
        .w_full()
        .child(page_header(
            "Playback",
            "Output devices and active application streams.",
        ));

    let mut outputs_section = div().flex().flex_col().gap(px(10.0)).child(section_title(
        "Output devices",
        Some(format!("{} available", outputs.len())),
    ));
    for device in outputs {
        outputs_section = outputs_section.child(device_card_for(app, cx, device, accent));
    }
    content = content.child(outputs_section);

    let mut streams_section = div().flex().flex_col().gap(px(10.0)).child(section_title(
        "Application streams",
        Some(format!("{} active", streams.len())),
    ));
    if streams.is_empty() {
        streams_section =
            streams_section.child(empty_state("No applications are playing audio right now."));
    } else {
        for stream in streams {
            streams_section = streams_section.child(stream_card_for(app, cx, stream, accent));
        }
    }
    content.child(streams_section)
}

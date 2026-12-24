use gpui::{Context, Div, div, prelude::*, px};

use crate::app::SwaraApp;
use crate::ui::controls::device_card_for;
use crate::ui::{audio_placeholder, empty_state, page_header, section_title};

pub fn render(app: &SwaraApp, cx: &mut Context<SwaraApp>) -> Div {
    let accent = app.preferences().accent().color();
    let inputs = app.audio().inputs();

    let content = div()
        .flex()
        .flex_col()
        .gap(px(22.0))
        .w_full()
        .child(page_header("Recording", "Microphones and capture devices."));

    if let Some(placeholder) = audio_placeholder(app.audio()) {
        return content.child(placeholder);
    }

    let mut section = div().flex().flex_col().gap(px(10.0)).child(section_title(
        "Input devices",
        Some(format!("{} available", inputs.len())),
    ));

    if inputs.is_empty() {
        section = section.child(empty_state("No input devices detected."));
    } else {
        for device in inputs {
            section = section.child(device_card_for(app, cx, device, accent));
        }
    }

    content.child(section)
}

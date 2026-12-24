use gpui::{Context, Div, div, prelude::*, px};

use crate::app::SwaraApp;
use crate::ui::controls::device_card_for;
use crate::ui::{audio_placeholder, empty_state, page_header, section_title};

pub fn render(app: &SwaraApp, cx: &mut Context<SwaraApp>) -> Div {
    let accent = app.preferences().accent().color();
    let outputs = app.audio().outputs();
    let inputs = app.audio().inputs();

    let content = div()
        .flex()
        .flex_col()
        .gap(px(22.0))
        .w_full()
        .child(page_header("Devices", "Every audio device known to Swara."));

    if let Some(placeholder) = audio_placeholder(app.audio()) {
        return content.child(placeholder);
    }

    let mut outputs_section = div()
        .flex()
        .flex_col()
        .gap(px(10.0))
        .child(section_title("Outputs", Some(device_count(outputs.len()))));
    if outputs.is_empty() {
        outputs_section = outputs_section.child(empty_state("No output devices detected."));
    } else {
        for device in outputs {
            outputs_section = outputs_section.child(device_card_for(app, cx, device, accent));
        }
    }

    let mut inputs_section = div()
        .flex()
        .flex_col()
        .gap(px(10.0))
        .child(section_title("Inputs", Some(device_count(inputs.len()))));
    if inputs.is_empty() {
        inputs_section = inputs_section.child(empty_state("No input devices detected."));
    } else {
        for device in inputs {
            inputs_section = inputs_section.child(device_card_for(app, cx, device, accent));
        }
    }

    content.child(outputs_section).child(inputs_section)
}

fn device_count(count: usize) -> String {
    let suffix = if count == 1 { "" } else { "s" };
    format!("{count} device{suffix}")
}

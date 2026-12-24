use gpui::{Context, Div, div, prelude::*, px};

use crate::app::SwaraApp;
use crate::ui::controls::device_card_for;
use crate::ui::{page_header, section_title};

pub fn render(app: &SwaraApp, cx: &mut Context<SwaraApp>) -> Div {
    let accent = app.preferences().accent().color();
    let outputs = app.audio().outputs();
    let inputs = app.audio().inputs();

    let mut outputs_section = div()
        .flex()
        .flex_col()
        .gap(px(10.0))
        .child(section_title("Outputs", Some(device_count(outputs.len()))));
    for device in outputs {
        outputs_section = outputs_section.child(device_card_for(app, cx, device, accent));
    }

    let mut inputs_section = div()
        .flex()
        .flex_col()
        .gap(px(10.0))
        .child(section_title("Inputs", Some(device_count(inputs.len()))));
    for device in inputs {
        inputs_section = inputs_section.child(device_card_for(app, cx, device, accent));
    }

    div()
        .flex()
        .flex_col()
        .gap(px(22.0))
        .w_full()
        .child(page_header("Devices", "Every audio device known to Swara."))
        .child(outputs_section)
        .child(inputs_section)
}

fn device_count(count: usize) -> String {
    let suffix = if count == 1 { "" } else { "s" };
    format!("{count} device{suffix}")
}

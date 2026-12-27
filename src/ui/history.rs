use gpui::{Context, Div, FontWeight, div, prelude::*, px};

use crate::app::SwaraApp;
use crate::audio::DeviceKind;
use crate::config::now_unix_secs;
use crate::ui::{empty_state, page_header, section_title, theme};

pub fn render(app: &SwaraApp, _cx: &mut Context<SwaraApp>) -> Div {
    let now = now_unix_secs();
    let history = app.history();

    let mut devices = div().flex().flex_col().gap(px(8.0));
    for entry in history.recent_devices(None) {
        let kind = match entry.kind {
            DeviceKind::Output => "Output",
            DeviceKind::Input => "Input",
        };
        devices = devices.child(row(
            entry.name.clone(),
            format!(
                "{kind} · {} · {}",
                entry.id,
                age_label(now, entry.last_seen_unix_secs)
            ),
        ));
    }
    if history.recent_devices(None).is_empty() {
        devices = devices.child(empty_state("No device history yet."));
    }

    let mut streams = div().flex().flex_col().gap(px(8.0));
    for entry in history.recent_streams() {
        let media = entry
            .media_name
            .clone()
            .unwrap_or_else(|| "Unknown media".to_string());
        streams = streams.child(row(
            entry.application_name.clone(),
            format!(
                "{} → {} · {}",
                media,
                entry.device_id,
                age_label(now, entry.last_seen_unix_secs)
            ),
        ));
    }
    if history.recent_streams().is_empty() {
        streams = streams.child(empty_state("No stream history yet."));
    }

    div()
        .flex()
        .flex_col()
        .gap(px(20.0))
        .w_full()
        .child(page_header(
            "History",
            "Devices and application streams seen by Swara.",
        ))
        .child(panel(
            "Devices",
            "Most recently seen devices first.",
            devices,
            history.recent_devices(None).len(),
        ))
        .child(panel(
            "Application streams",
            "Applications that played audio while Swara was running.",
            streams,
            history.recent_streams().len(),
        ))
}

fn panel(title: &'static str, subtitle: &'static str, content: Div, count: usize) -> Div {
    div()
        .flex()
        .flex_col()
        .gap(px(12.0))
        .p(px(20.0))
        .rounded(px(16.0))
        .bg(theme::surface())
        .border_1()
        .border_color(theme::border())
        .shadow_sm()
        .child(section_title(title, Some(format!("{count} recorded"))))
        .child(
            div()
                .text_size(px(12.0))
                .text_color(theme::text_muted())
                .child(subtitle),
        )
        .child(content)
}

fn row(title: String, detail: String) -> Div {
    div()
        .flex()
        .flex_col()
        .gap(px(2.0))
        .p(px(12.0))
        .rounded(px(10.0))
        .bg(theme::surface_raised())
        .border_1()
        .border_color(theme::border())
        .child(
            div()
                .text_size(px(13.0))
                .font_weight(FontWeight::SEMIBOLD)
                .child(title),
        )
        .child(
            div()
                .text_size(px(11.0))
                .text_color(theme::text_muted())
                .child(detail),
        )
}

fn age_label(now: u64, then: u64) -> String {
    let seconds = now.saturating_sub(then);
    if seconds < 60 {
        format!("{seconds}s ago")
    } else if seconds < 3600 {
        format!("{}m ago", seconds / 60)
    } else if seconds < 86_400 {
        format!("{}h ago", seconds / 3600)
    } else {
        format!("{}d ago", seconds / 86_400)
    }
}

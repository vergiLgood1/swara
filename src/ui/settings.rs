use gpui::{ClickEvent, Context, Div, FontWeight, Rgba, Window, div, prelude::*, px};

use crate::app::SwaraApp;
use crate::config::Accent;
use crate::ui::{page_header, theme};

pub fn render(app: &SwaraApp, cx: &mut Context<SwaraApp>) -> Div {
    let current = app.preferences().accent();

    let swatches = div().flex().flex_wrap().gap(px(10.0)).children(
        Accent::ALL
            .into_iter()
            .map(|choice| accent_swatch(choice, choice == current, cx)),
    );

    let appearance = panel(
        "Appearance",
        "Accent color for active controls and highlights.",
    )
    .child(swatches);

    let (status_label, status_color) = if app.audio().is_unavailable() {
        ("Unavailable", theme::danger())
    } else if app.audio().last_error().is_some() {
        ("Error", theme::danger())
    } else if app.audio().is_loading() {
        ("Connecting", theme::text_muted())
    } else {
        ("Connected", theme::success())
    };

    let connection = panel("Connection", "Audio backend status.")
        .child(info_row(
            "Backend",
            app.audio().backend_name().to_string(),
            None,
        ))
        .child(info_row(
            "Status",
            status_label.to_string(),
            Some(status_color),
        ))
        .child(info_row(
            "Transport",
            "PipeWire · PulseAudio protocol".to_string(),
            None,
        ))
        .child(info_row(
            "Devices",
            format!(
                "{} outputs · {} inputs",
                app.audio().outputs().len(),
                app.audio().inputs().len()
            ),
            None,
        ));

    let shortcuts = panel(
        "Keyboard shortcuts",
        "Available while the Swara window is focused.",
    )
    .child(shortcut_row(
        "Switch tabs",
        &["Ctrl+1", "Ctrl+2", "Ctrl+3", "Ctrl+4"],
    ))
    .child(shortcut_row("Cycle tabs", &["Ctrl+Tab", "Ctrl+Shift+Tab"]))
    .child(shortcut_row("Refresh audio", &["Ctrl+R", "F5"]))
    .child(shortcut_row("Quit", &["Ctrl+Q"]));

    let about = panel("About", "Swara — native Linux audio control.")
        .child(info_row(
            "Version",
            env!("CARGO_PKG_VERSION").to_string(),
            None,
        ))
        .child(info_row("License", "MIT OR Apache-2.0".to_string(), None));

    div()
        .flex()
        .flex_col()
        .gap(px(18.0))
        .w_full()
        .child(page_header(
            "Settings",
            "Appearance, connection, shortcuts, and application info.",
        ))
        .child(appearance)
        .child(connection)
        .child(shortcuts)
        .child(about)
}

fn accent_swatch(
    choice: Accent,
    selected: bool,
    cx: &mut Context<SwaraApp>,
) -> gpui::Stateful<Div> {
    let color = choice.color();
    let border = if selected {
        color.opacity(0.6)
    } else {
        theme::border()
    };
    let background = if selected {
        color.opacity(0.14)
    } else {
        theme::surface_raised()
    };
    let hover_color = color;

    div()
        .id(format!("accent-{}", choice.label()))
        .flex()
        .items_center()
        .gap(px(10.0))
        .h(px(46.0))
        .px(px(14.0))
        .rounded(px(12.0))
        .bg(background)
        .border_1()
        .border_color(border)
        .cursor_pointer()
        .hover(move |style| style.border_color(hover_color.opacity(0.6)))
        .on_click(cx.listener(
            move |app: &mut SwaraApp,
                  _: &ClickEvent,
                  _: &mut Window,
                  cx: &mut Context<SwaraApp>| {
                app.set_accent(choice, cx);
            },
        ))
        .child(div().size(px(18.0)).rounded_full().bg(color))
        .child(
            div()
                .text_size(px(13.0))
                .font_weight(if selected {
                    FontWeight::SEMIBOLD
                } else {
                    FontWeight::MEDIUM
                })
                .text_color(if selected {
                    theme::text()
                } else {
                    theme::text_muted()
                })
                .child(choice.label()),
        )
}

fn shortcut_row(label: &'static str, keys: &[&'static str]) -> Div {
    div()
        .flex()
        .items_center()
        .justify_between()
        .gap(px(16.0))
        .py(px(4.0))
        .child(
            div()
                .text_size(px(12.0))
                .text_color(theme::text_faint())
                .child(label),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(6.0))
                .children(keys.iter().map(|key| {
                    div()
                        .flex()
                        .items_center()
                        .h(px(24.0))
                        .px(px(7.0))
                        .rounded(px(7.0))
                        .bg(theme::surface_raised())
                        .border_1()
                        .border_color(theme::border())
                        .text_size(px(11.0))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(theme::text_muted())
                        .child(*key)
                })),
        )
}

fn panel(title: &'static str, subtitle: &'static str) -> Div {
    div()
        .flex()
        .flex_col()
        .gap(px(14.0))
        .p(px(20.0))
        .rounded(px(16.0))
        .bg(theme::surface())
        .border_1()
        .border_color(theme::border())
        .shadow_sm()
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(3.0))
                .child(
                    div()
                        .text_size(px(15.0))
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(title),
                )
                .child(
                    div()
                        .text_size(px(12.0))
                        .text_color(theme::text_muted())
                        .child(subtitle),
                ),
        )
}

fn info_row(label: &'static str, value: String, value_color: Option<Rgba>) -> Div {
    let color = value_color.unwrap_or_else(theme::text_muted);

    div()
        .flex()
        .items_center()
        .justify_between()
        .gap(px(16.0))
        .py(px(4.0))
        .child(
            div()
                .text_size(px(12.0))
                .text_color(theme::text_faint())
                .child(label),
        )
        .child(
            div()
                .text_size(px(13.0))
                .font_weight(FontWeight::MEDIUM)
                .text_color(color)
                .child(value),
        )
}

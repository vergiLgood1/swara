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

    let connection = panel("Connection", "Audio backend status.")
        .child(info_row(
            "Backend",
            app.audio().backend_name().to_string(),
            None,
        ))
        .child(info_row(
            "Status",
            "Connected (mock data)".to_string(),
            Some(theme::success()),
        ))
        .child(info_row("Mode", "Phase 2 UI preview".to_string(), None));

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
            "Appearance, connection, and application info.",
        ))
        .child(appearance)
        .child(connection)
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

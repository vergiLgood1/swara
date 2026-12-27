use gpui::{ClickEvent, Context, Div, FontWeight, Rgba, Window, div, prelude::*, px, rgba, svg};

use crate::app::SwaraApp;
use crate::ui::components::pill_button;
use crate::ui::{Tab, devices, dsp, history, playback, recording, settings, theme};

pub fn render(app: &SwaraApp, cx: &mut Context<SwaraApp>) -> Div {
    let accent = app.preferences().accent().color();
    let active_tab = app.active_tab();
    let backend_name = app.audio().backend_name();
    let has_error = app.audio().last_error().is_some();
    let is_loading = app.audio().is_loading();

    let content = match active_tab {
        Tab::Playback => playback::render(app, cx),
        Tab::Recording => recording::render(app, cx),
        Tab::Devices => devices::render(app, cx),
        Tab::Dsp => dsp::render(app, cx),
        Tab::History => history::render(app, cx),
        Tab::Settings => settings::render(app, cx),
    };

    let mut main = div().flex().flex_col().flex_1().min_w(px(0.0)).h_full();
    if let Some(error) = app.audio().last_error() {
        let message = format!("Audio error: {error}");
        let on_retry = cx.listener(
            |app: &mut SwaraApp, _: &ClickEvent, _: &mut Window, cx: &mut Context<SwaraApp>| {
                app.refresh_audio(cx);
            },
        );
        main = main.child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .gap(px(12.0))
                .mx(px(28.0))
                .mt(px(20.0))
                .p(px(12.0))
                .rounded(px(12.0))
                .bg(theme::danger().opacity(0.14))
                .border_1()
                .border_color(theme::danger().opacity(0.4))
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.0))
                        .text_size(px(12.0))
                        .text_color(theme::danger())
                        .line_clamp(2)
                        .child(message),
                )
                .child(pill_button("retry-audio", "Retry", accent, on_retry).flex_none()),
        );
    }
    main = main.child(
        div()
            .id("main-scroll")
            .flex()
            .flex_col()
            .flex_1()
            .min_h(px(0.0))
            .overflow_y_scroll()
            .child(div().p(px(28.0)).child(content)),
    );

    div()
        .flex()
        .size_full()
        .bg(theme::bg())
        .text_color(theme::text())
        .child(sidebar(
            active_tab,
            accent,
            backend_name,
            has_error,
            is_loading,
            cx,
        ))
        .child(main)
}

fn sidebar(
    active_tab: Tab,
    accent: Rgba,
    backend_name: &'static str,
    has_error: bool,
    is_loading: bool,
    cx: &mut Context<SwaraApp>,
) -> Div {
    let mut nav = div().flex().flex_col().gap(px(4.0));
    for tab in Tab::ALL {
        nav = nav.child(nav_item(tab, tab == active_tab, accent, cx));
    }

    div()
        .flex()
        .flex_col()
        .gap(px(22.0))
        .w(px(224.0))
        .h_full()
        .p(px(18.0))
        .bg(theme::sidebar())
        .border_r_1()
        .border_color(theme::border())
        .child(brand(accent))
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(8.0))
                .child(
                    div()
                        .px(px(12.0))
                        .text_size(px(10.0))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(theme::text_faint())
                        .child("NAVIGATION"),
                )
                .child(nav),
        )
        .child(div().flex_1())
        .child(connection_card(backend_name, has_error, is_loading))
        .child(
            div()
                .text_size(px(10.0))
                .text_color(theme::text_faint())
                .child(format!("Swara v{}", env!("CARGO_PKG_VERSION"))),
        )
}

fn brand(accent: Rgba) -> Div {
    let logo = div()
        .flex()
        .items_end()
        .justify_center()
        .gap(px(3.0))
        .size(px(36.0))
        .pb(px(9.0))
        .rounded(px(11.0))
        .bg(accent)
        .child(logo_bar(8.0))
        .child(logo_bar(16.0))
        .child(logo_bar(11.0));

    div()
        .flex()
        .items_center()
        .gap(px(11.0))
        .px(px(4.0))
        .child(logo)
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(1.0))
                .child(
                    div()
                        .text_size(px(18.0))
                        .font_weight(FontWeight::BOLD)
                        .child("Swara"),
                )
                .child(
                    div()
                        .text_size(px(11.0))
                        .text_color(theme::text_muted())
                        .child("Audio control"),
                ),
        )
}

fn logo_bar(height: f32) -> Div {
    div()
        .w(px(3.0))
        .h(px(height))
        .rounded_full()
        .bg(theme::bg())
}

fn nav_item(
    tab: Tab,
    is_active: bool,
    accent: Rgba,
    cx: &mut Context<SwaraApp>,
) -> gpui::Stateful<Div> {
    let icon_color = if is_active {
        accent
    } else {
        theme::text_muted()
    };
    let text_color = if is_active {
        theme::text()
    } else {
        theme::text_muted()
    };
    let background = if is_active {
        accent.opacity(0.14)
    } else {
        rgba(0x00000000)
    };

    div()
        .id(format!("nav-{}", tab.label()))
        .flex()
        .items_center()
        .gap(px(11.0))
        .h(px(42.0))
        .px(px(12.0))
        .rounded(px(12.0))
        .bg(background)
        .text_color(text_color)
        .cursor_pointer()
        .hover(move |style| {
            if is_active {
                style
            } else {
                style.bg(theme::overlay()).text_color(theme::text())
            }
        })
        .on_click(cx.listener(
            move |app: &mut SwaraApp,
                  _: &gpui::ClickEvent,
                  _: &mut gpui::Window,
                  cx: &mut Context<SwaraApp>| {
                app.set_tab(tab, cx);
            },
        ))
        .child(svg().path(tab.icon()).size(px(18.0)).text_color(icon_color))
        .child(
            div()
                .text_size(px(14.0))
                .font_weight(if is_active {
                    FontWeight::SEMIBOLD
                } else {
                    FontWeight::MEDIUM
                })
                .child(tab.label()),
        )
}

fn connection_card(backend_name: &'static str, has_error: bool, is_loading: bool) -> Div {
    let (status_color, status_label) = if has_error {
        (theme::danger(), "Audio error")
    } else if is_loading {
        (theme::text_muted(), "Connecting")
    } else {
        (theme::success(), "Connected")
    };

    div()
        .flex()
        .flex_col()
        .gap(px(7.0))
        .p(px(12.0))
        .rounded(px(14.0))
        .bg(theme::surface())
        .border_1()
        .border_color(theme::border())
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(8.0))
                .child(div().size(px(8.0)).rounded_full().bg(status_color))
                .child(
                    div()
                        .text_size(px(12.0))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(status_color)
                        .child(status_label),
                ),
        )
        .child(
            div()
                .text_size(px(11.0))
                .text_color(theme::text_muted())
                .child(backend_name),
        )
        .child(
            div()
                .text_size(px(10.0))
                .text_color(theme::text_faint())
                .child("PipeWire · PulseAudio protocol"),
        )
}

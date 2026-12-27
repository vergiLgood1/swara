use gpui::{ClickEvent, Context, Div, FontWeight, Rgba, Window, div, prelude::*, px};

use crate::app::SwaraApp;
use crate::audio::DeviceKind;
use crate::config::{Accent, ThemeMode};
use crate::ui::components::pill_button;
use crate::ui::{page_header, theme};

pub fn render(app: &SwaraApp, cx: &mut Context<SwaraApp>) -> Div {
    let current = app.preferences().accent();
    let theme_mode = app.preferences().theme_mode();
    let accent = theme::accent();

    let theme_options = div().flex().flex_col().gap(px(8.0)).children(
        ThemeMode::ALL
            .into_iter()
            .map(|mode| theme_option(mode, mode == theme_mode, cx)),
    );

    let mut appearance = panel(
        "Appearance",
        "Theme source and accent color for active controls and highlights.",
    )
    .child(theme_options);

    match theme_mode {
        ThemeMode::Caelestia => {
            if let Some(scheme) = app.caelestia_scheme() {
                let detail = if scheme.variant().is_empty() {
                    format!("{} · {}", scheme.name(), scheme.mode())
                } else {
                    format!(
                        "{} · {} · {}",
                        scheme.name(),
                        scheme.mode(),
                        scheme.variant()
                    )
                };
                appearance = appearance
                    .child(info_row("Scheme", detail, None))
                    .child(info_row(
                        "Source",
                        scheme.source().display().to_string(),
                        None,
                    ));
            } else {
                appearance = appearance.child(info_row(
                    "Scheme",
                    "Fallback — Caelestia scheme not found".to_string(),
                    Some(theme::text_muted()),
                ));
            }
        }
        ThemeMode::Swara => {
            let swatches = div().flex().flex_wrap().gap(px(10.0)).children(
                Accent::ALL
                    .into_iter()
                    .map(|choice| accent_swatch(choice, choice == current, cx)),
            );
            appearance = appearance.child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(8.0))
                    .child(
                        div()
                            .text_size(px(12.0))
                            .text_color(theme::text_faint())
                            .child("Accent color"),
                    )
                    .child(swatches),
            );
        }
    }

    let (status_label, status_color) = if app.audio().is_unavailable() {
        ("Unavailable", theme::danger())
    } else if app.audio().last_error().is_some() {
        ("Error", theme::danger())
    } else if app.audio().is_loading() {
        ("Connecting", theme::text_muted())
    } else {
        ("Connected", theme::success())
    };

    let preferred_output = app
        .preferences()
        .preferred_device(DeviceKind::Output)
        .unwrap_or("Automatic");
    let preferred_input = app
        .preferences()
        .preferred_device(DeviceKind::Input)
        .unwrap_or("Automatic");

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
                "{} outputs · {} inputs · {} cards",
                app.audio().outputs().len(),
                app.audio().inputs().len(),
                app.audio().cards().len()
            ),
            None,
        ))
        .child(info_row(
            "Preferred output",
            preferred_output.to_string(),
            None,
        ))
        .child(info_row(
            "Preferred input",
            preferred_input.to_string(),
            None,
        ));

    let tray_detail = if app.preferences().tray_enabled() {
        if app.tray_running() {
            "Tray icon active".to_string()
        } else if let Some(error) = app.tray_error() {
            format!("Unavailable: {error}")
        } else {
            "Starting tray service".to_string()
        }
    } else {
        "Disabled".to_string()
    };
    let ipc_detail = match app.ipc_error() {
        Some(error) => format!("Unavailable: {error}"),
        None => format!("Listening at {}", app.ipc_socket().display()),
    };

    let integration = panel(
        "Desktop integration",
        "Tray, CLI control, and visualizer capture.",
    )
    .child(toggle_row(
        "tray-toggle",
        "System tray",
        tray_detail,
        app.preferences().tray_enabled(),
        accent,
        cx.listener(
            |app: &mut SwaraApp, _: &ClickEvent, _: &mut Window, cx: &mut Context<SwaraApp>| {
                let enabled = !app.preferences().tray_enabled();
                app.set_tray_enabled(enabled, cx);
            },
        ),
    ))
    .child(toggle_row(
        "visualizer-toggle",
        "Spectrum visualizer",
        "Captures the output monitor while DSP & EQ tab is open.".to_string(),
        app.preferences().visualizer_enabled(),
        accent,
        cx.listener(
            |app: &mut SwaraApp, _: &ClickEvent, _: &mut Window, cx: &mut Context<SwaraApp>| {
                let enabled = !app.preferences().visualizer_enabled();
                app.set_visualizer_enabled(enabled, cx);
            },
        ),
    ))
    .child(toggle_row(
        "restore-devices-toggle",
        "Restore preferred devices",
        "Re-select saved output and input after devices reconnect.".to_string(),
        app.preferences().restore_preferred_devices(),
        accent,
        cx.listener(
            |app: &mut SwaraApp, _: &ClickEvent, _: &mut Window, cx: &mut Context<SwaraApp>| {
                let enabled = !app.preferences().restore_preferred_devices();
                app.set_restore_preferred_devices(enabled, cx);
            },
        ),
    ))
    .child(info_row("CLI / IPC", ipc_detail, None));

    let reset = panel(
        "Reset",
        "Clear saved device memory or restore defaults, then select built-in speaker and microphone.",
    )
    .child(
        div()
            .flex()
            .flex_wrap()
            .justify_end()
            .gap(px(8.0))
            .child(pill_button(
                "reset-devices",
                "Reset device memory",
                accent,
                cx.listener(
                    |app: &mut SwaraApp,
                     _: &ClickEvent,
                     _: &mut Window,
                     cx: &mut Context<SwaraApp>| {
                        app.reset_device_memory(cx);
                    },
                ),
            ))
            .child(pill_button(
                "reset-all",
                "Reset all settings",
                accent,
                cx.listener(
                    |app: &mut SwaraApp,
                     _: &ClickEvent,
                     _: &mut Window,
                     cx: &mut Context<SwaraApp>| {
                        app.reset_all_settings(cx);
                    },
                ),
            )),
    );

    let shortcuts = panel(
        "Keyboard shortcuts",
        "Available while the Swara window is focused.",
    )
    .child(shortcut_row(
        "Switch tabs",
        &["Ctrl+1", "Ctrl+2", "Ctrl+3", "Ctrl+4", "Ctrl+5", "Ctrl+6"],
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

    let mut content = div()
        .flex()
        .flex_col()
        .gap(px(18.0))
        .w_full()
        .child(page_header(
            "Settings",
            "Appearance, connection, integrations, shortcuts, and application info.",
        ));

    if let Some(error) = app.config_error() {
        content = content.child(error_banner(format!("Config error: {error}")));
    }
    if let Some(error) = app.dsp_error() {
        content = content.child(error_banner(format!("DSP error: {error}")));
    }

    content
        .child(appearance)
        .child(connection)
        .child(integration)
        .child(reset)
        .child(shortcuts)
        .child(about)
}

fn toggle_row(
    id: impl Into<gpui::ElementId>,
    label: &'static str,
    detail: String,
    enabled: bool,
    accent: Rgba,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut gpui::App) + 'static,
) -> gpui::Stateful<Div> {
    div()
        .id(id)
        .flex()
        .items_center()
        .justify_between()
        .gap(px(16.0))
        .p(px(10.0))
        .rounded(px(12.0))
        .bg(theme::surface_raised())
        .border_1()
        .border_color(theme::border())
        .cursor_pointer()
        .hover(move |style| style.border_color(accent.opacity(0.45)))
        .on_click(on_click)
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(2.0))
                .min_w(px(0.0))
                .child(
                    div()
                        .text_size(px(13.0))
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(label),
                )
                .child(
                    div()
                        .text_size(px(11.0))
                        .text_color(theme::text_muted())
                        .child(detail),
                ),
        )
        .child(
            div()
                .flex()
                .items_center()
                .justify_center()
                .h(px(26.0))
                .w(px(54.0))
                .rounded_full()
                .bg(if enabled {
                    accent.opacity(0.18)
                } else {
                    theme::track()
                })
                .border_1()
                .border_color(if enabled {
                    accent.opacity(0.55)
                } else {
                    theme::border()
                })
                .text_size(px(11.0))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(if enabled { accent } else { theme::text_faint() })
                .child(if enabled { "On" } else { "Off" }),
        )
}

fn theme_option(
    mode: ThemeMode,
    selected: bool,
    cx: &mut Context<SwaraApp>,
) -> gpui::Stateful<Div> {
    let accent = theme::accent();
    let (title, detail) = match mode {
        ThemeMode::Caelestia => (
            "Caelestia",
            "Follow the active Caelestia Shell colour scheme automatically.",
        ),
        ThemeMode::Swara => (
            "Swara",
            "Use the built-in dark palette with a fixed accent color.",
        ),
    };
    let border = if selected {
        accent.opacity(0.6)
    } else {
        theme::border()
    };
    let background = if selected {
        accent.opacity(0.12)
    } else {
        theme::surface_raised()
    };

    div()
        .id(format!("theme-{}", mode.label()))
        .flex()
        .items_center()
        .justify_between()
        .gap(px(16.0))
        .p(px(12.0))
        .rounded(px(12.0))
        .bg(background)
        .border_1()
        .border_color(border)
        .cursor_pointer()
        .hover(move |style| style.border_color(accent.opacity(0.6)))
        .on_click(cx.listener(
            move |app: &mut SwaraApp,
                  _: &ClickEvent,
                  _: &mut Window,
                  cx: &mut Context<SwaraApp>| {
                app.set_theme_mode(mode, cx);
            },
        ))
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(3.0))
                .min_w(px(0.0))
                .child(
                    div()
                        .text_size(px(13.0))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(if selected {
                            theme::text()
                        } else {
                            theme::text_muted()
                        })
                        .child(title),
                )
                .child(
                    div()
                        .text_size(px(11.0))
                        .text_color(theme::text_muted())
                        .child(detail),
                ),
        )
        .child(
            div()
                .flex()
                .items_center()
                .justify_center()
                .h(px(24.0))
                .px(px(10.0))
                .rounded_full()
                .bg(if selected {
                    accent.opacity(0.18)
                } else {
                    theme::surface_hover()
                })
                .border_1()
                .border_color(if selected {
                    accent.opacity(0.55)
                } else {
                    theme::border()
                })
                .text_size(px(11.0))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(if selected {
                    accent
                } else {
                    theme::text_faint()
                })
                .child(if selected { "Active" } else { "Select" }),
        )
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

fn error_banner(message: String) -> Div {
    div()
        .p(px(12.0))
        .rounded(px(12.0))
        .bg(theme::danger().opacity(0.14))
        .border_1()
        .border_color(theme::danger().opacity(0.4))
        .text_size(px(12.0))
        .text_color(theme::danger())
        .child(message)
}

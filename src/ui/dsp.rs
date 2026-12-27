use gpui::{ClickEvent, Context, Div, FontWeight, Rgba, Stateful, Window, div, prelude::*, px};

use crate::app::SwaraApp;
use crate::dsp::{AudioProfile, EQ_BAND_LABELS, MAX_BOOST_DB, MAX_GAIN_DB, MIN_GAIN_DB};
use crate::ui::{page_header, theme};

pub fn render(app: &SwaraApp, cx: &mut Context<SwaraApp>) -> Div {
    let accent = app.preferences().accent().color();
    let active_profile = app.preferences().active_profile();
    let eq_enabled = app.preferences().equalizer().enabled;
    let visualizer_enabled = app.preferences().visualizer_enabled();

    let mut content = div()
        .flex()
        .flex_col()
        .gap(px(20.0))
        .w_full()
        .child(page_header(
            "DSP & EQ",
            "Equalizer, audio profiles, effects, and live spectrum.",
        ));

    if let Some(error) = app.dsp_error() {
        content = content.child(error_banner(format!("DSP error: {error}")));
    }

    let profile_buttons = AudioProfile::ALL.into_iter().map(|profile| {
        let selected = profile == active_profile;
        let on_click = cx.listener(
            move |app: &mut SwaraApp,
                  _: &ClickEvent,
                  _: &mut Window,
                  cx: &mut Context<SwaraApp>| {
                app.set_audio_profile(profile, cx);
            },
        );
        choice_button(
            format!("profile-{}", profile.label()),
            profile.label(),
            selected,
            accent,
            on_click,
        )
    });

    let profiles = panel(
        "Audio profiles",
        "One-click tuning for common listening scenarios.",
    )
    .child(
        div()
            .flex()
            .flex_wrap()
            .gap(px(8.0))
            .children(profile_buttons),
    )
    .child(
        div()
            .flex()
            .items_center()
            .gap(px(10.0))
            .child(
                div()
                    .text_size(px(12.0))
                    .text_color(theme::text_muted())
                    .child(active_profile.description()),
            )
            .child(div().flex_1())
            .child(choice_button(
                "dsp-toggle",
                if eq_enabled {
                    "DSP enabled"
                } else {
                    "DSP bypassed"
                },
                eq_enabled,
                accent,
                cx.listener(
                    |app: &mut SwaraApp,
                     _: &ClickEvent,
                     _: &mut Window,
                     cx: &mut Context<SwaraApp>| {
                        let enabled = !app.preferences().equalizer().enabled;
                        app.set_dsp_enabled(enabled, cx);
                    },
                ),
            )),
    );

    let visualizer = panel(
        "Spectrum visualizer",
        "Live FFT of the default output monitor. Capture runs while this tab is open.",
    )
    .child(visualizer_bars(app, accent, visualizer_enabled));

    let equalizer_settings = app.preferences().equalizer();
    let mut eq_rows = div().flex().flex_col().gap(px(8.0));
    for (band, label) in EQ_BAND_LABELS.iter().enumerate() {
        let gain = equalizer_settings.gain_db(band).unwrap_or(0.0);
        let band_copy = band;
        let minus = cx.listener(
            move |app: &mut SwaraApp,
                  _: &ClickEvent,
                  _: &mut Window,
                  cx: &mut Context<SwaraApp>| {
                let current = app
                    .preferences()
                    .equalizer()
                    .gain_db(band_copy)
                    .unwrap_or(0.0);
                app.set_eq_band(band_copy, current - 1.0, cx);
            },
        );
        let plus = cx.listener(
            move |app: &mut SwaraApp,
                  _: &ClickEvent,
                  _: &mut Window,
                  cx: &mut Context<SwaraApp>| {
                let current = app
                    .preferences()
                    .equalizer()
                    .gain_db(band_copy)
                    .unwrap_or(0.0);
                app.set_eq_band(band_copy, current + 1.0, cx);
            },
        );
        eq_rows = eq_rows.child(eq_row(band, label, gain, accent, minus, plus));
    }
    let equalizer = panel(
        "10-band equalizer",
        "Gains in dB, from -12 to +12. Changes apply immediately to the filter chain.",
    )
    .child(eq_rows)
    .child(div().flex().justify_end().child(small_button(
        "eq-reset",
        "Reset EQ",
        accent,
        cx.listener(
            |app: &mut SwaraApp, _: &ClickEvent, _: &mut Window, cx: &mut Context<SwaraApp>| {
                app.reset_equalizer(cx);
            },
        ),
    )));

    let effects = app.preferences().effects();
    let bass = effects.bass_boost_db();
    let clarity = effects.clarity_db();
    let effects_panel = panel(
        "Audio enhancement",
        "Low-shelf bass boost and presence clarity applied after the equalizer.",
    )
    .child(effect_row(
        "Bass boost",
        bass,
        MAX_BOOST_DB,
        accent,
        cx.listener(
            |app: &mut SwaraApp, _: &ClickEvent, _: &mut Window, cx: &mut Context<SwaraApp>| {
                let next = app.preferences().effects().bass_boost_db() - 1.0;
                app.set_bass_boost(next, cx);
            },
        ),
        cx.listener(
            |app: &mut SwaraApp, _: &ClickEvent, _: &mut Window, cx: &mut Context<SwaraApp>| {
                let next = app.preferences().effects().bass_boost_db() + 1.0;
                app.set_bass_boost(next, cx);
            },
        ),
    ))
    .child(effect_row(
        "Clarity",
        clarity,
        MAX_BOOST_DB,
        accent,
        cx.listener(
            |app: &mut SwaraApp, _: &ClickEvent, _: &mut Window, cx: &mut Context<SwaraApp>| {
                let next = app.preferences().effects().clarity_db() - 1.0;
                app.set_clarity(next, cx);
            },
        ),
        cx.listener(
            |app: &mut SwaraApp, _: &ClickEvent, _: &mut Window, cx: &mut Context<SwaraApp>| {
                let next = app.preferences().effects().clarity_db() + 1.0;
                app.set_clarity(next, cx);
            },
        ),
    ));

    content
        .child(profiles)
        .child(visualizer)
        .child(equalizer)
        .child(effects_panel)
}

fn visualizer_bars(app: &SwaraApp, accent: Rgba, enabled: bool) -> Div {
    if !enabled {
        return div()
            .text_size(px(12.0))
            .text_color(theme::text_faint())
            .child("Visualizer disabled in Settings.");
    }
    let bands = app.visualizer_bands();
    let bars = bands.into_iter().enumerate().map(|(index, level)| {
        let height = 6.0 + level.clamp(0.0, 1.0) * 72.0;
        let opacity = 0.55 + level.clamp(0.0, 1.0) * 0.45;
        div()
            .w(px(10.0))
            .h(px(height))
            .rounded_full()
            .bg(accent.opacity(opacity))
            .id(format!("visualizer-band-{index}"))
    });
    div()
        .flex()
        .items_end()
        .justify_between()
        .gap(px(4.0))
        .h(px(88.0))
        .w_full()
        .px(px(4.0))
        .children(bars)
}

fn eq_row(
    band: usize,
    label: &'static str,
    gain: f32,
    accent: Rgba,
    minus: impl Fn(&ClickEvent, &mut Window, &mut gpui::App) + 'static,
    plus: impl Fn(&ClickEvent, &mut Window, &mut gpui::App) + 'static,
) -> Div {
    let normalized = ((gain - MIN_GAIN_DB) / (MAX_GAIN_DB - MIN_GAIN_DB)).clamp(0.0, 1.0);
    let fill = (normalized * 180.0).max(2.0);
    div()
        .flex()
        .items_center()
        .gap(px(10.0))
        .child(
            div()
                .w(px(34.0))
                .text_size(px(12.0))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(theme::text_muted())
                .child(label.to_string()),
        )
        .child(small_button(format!("eq-minus-{band}"), "-", accent, minus))
        .child(
            div()
                .relative()
                .w(px(180.0))
                .h(px(8.0))
                .rounded_full()
                .bg(theme::track())
                .child(
                    div()
                        .absolute()
                        .top(px(0.0))
                        .left(px(0.0))
                        .h(px(8.0))
                        .w(px(fill))
                        .rounded_full()
                        .bg(accent),
                ),
        )
        .child(small_button(format!("eq-plus-{band}"), "+", accent, plus))
        .child(
            div()
                .w(px(58.0))
                .text_right()
                .text_size(px(12.0))
                .text_color(if gain.abs() < 0.01 {
                    theme::text_faint()
                } else {
                    theme::text()
                })
                .child(format!("{gain:+.1} dB")),
        )
        .child(
            div()
                .flex_1()
                .text_size(px(11.0))
                .text_color(theme::text_faint())
                .child(format!("band {}", band + 1)),
        )
}

fn effect_row(
    label: &'static str,
    gain: f32,
    max: f32,
    accent: Rgba,
    minus: impl Fn(&ClickEvent, &mut Window, &mut gpui::App) + 'static,
    plus: impl Fn(&ClickEvent, &mut Window, &mut gpui::App) + 'static,
) -> Div {
    let normalized = (gain / max).clamp(0.0, 1.0);
    let fill = (normalized * 180.0).max(2.0);
    div()
        .flex()
        .items_center()
        .gap(px(10.0))
        .child(
            div()
                .w(px(84.0))
                .text_size(px(12.0))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(theme::text_muted())
                .child(label),
        )
        .child(small_button(
            format!("effect-{label}-minus"),
            "-",
            accent,
            minus,
        ))
        .child(
            div()
                .relative()
                .w(px(180.0))
                .h(px(8.0))
                .rounded_full()
                .bg(theme::track())
                .child(
                    div()
                        .absolute()
                        .top(px(0.0))
                        .left(px(0.0))
                        .h(px(8.0))
                        .w(px(fill))
                        .rounded_full()
                        .bg(accent),
                ),
        )
        .child(small_button(
            format!("effect-{label}-plus"),
            "+",
            accent,
            plus,
        ))
        .child(
            div()
                .w(px(58.0))
                .text_right()
                .text_size(px(12.0))
                .text_color(theme::text())
                .child(format!("{gain:+.1} dB")),
        )
        .child(div().flex_1())
}

fn choice_button(
    id: impl Into<gpui::ElementId>,
    label: &'static str,
    selected: bool,
    accent: Rgba,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut gpui::App) + 'static,
) -> Stateful<Div> {
    div()
        .id(id)
        .flex()
        .items_center()
        .justify_center()
        .h(px(32.0))
        .px(px(14.0))
        .rounded(px(10.0))
        .bg(if selected {
            accent.opacity(0.16)
        } else {
            theme::surface_raised()
        })
        .border_1()
        .border_color(if selected {
            accent.opacity(0.5)
        } else {
            theme::border()
        })
        .text_color(if selected {
            accent
        } else {
            theme::text_muted()
        })
        .text_size(px(12.0))
        .font_weight(FontWeight::SEMIBOLD)
        .cursor_pointer()
        .hover(move |style| style.border_color(accent.opacity(0.5)).text_color(accent))
        .on_click(on_click)
        .child(label)
}

fn small_button(
    id: impl Into<gpui::ElementId>,
    label: &'static str,
    accent: Rgba,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut gpui::App) + 'static,
) -> Stateful<Div> {
    div()
        .id(id)
        .flex()
        .items_center()
        .justify_center()
        .size(px(26.0))
        .rounded(px(8.0))
        .bg(theme::surface_raised())
        .border_1()
        .border_color(theme::border())
        .text_color(theme::text_muted())
        .text_size(px(14.0))
        .font_weight(FontWeight::SEMIBOLD)
        .cursor_pointer()
        .hover(move |style| {
            style
                .bg(accent.opacity(0.16))
                .border_color(accent.opacity(0.45))
                .text_color(accent)
        })
        .on_click(on_click)
        .child(label)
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

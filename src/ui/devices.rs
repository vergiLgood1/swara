use gpui::{ClickEvent, Context, Div, FontWeight, Rgba, Window, div, prelude::*, px};

use crate::app::SwaraApp;
use crate::audio::AudioCard;
use crate::ui::controls::device_card_for;
use crate::ui::{audio_placeholder, empty_state, page_header, section_title, theme};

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

    content
        .child(outputs_section)
        .child(inputs_section)
        .child(cards_section(app, cx, accent))
}

fn cards_section(app: &SwaraApp, cx: &mut Context<SwaraApp>, accent: Rgba) -> Div {
    let cards = app.audio().cards();
    let mut section = div().flex().flex_col().gap(px(10.0)).child(section_title(
        "Cards & Bluetooth profiles",
        Some(card_count(cards.len())),
    ));

    if cards.is_empty() {
        return section.child(empty_state("No audio cards detected."));
    }

    for card in cards {
        section = section.child(card_panel(card, accent, cx));
    }
    section
}

fn card_panel(card: &AudioCard, accent: Rgba, cx: &mut Context<SwaraApp>) -> Div {
    let card_id = card.id.clone();
    let active_profile = card.active_profile.clone();
    let mut profiles = div().flex().flex_wrap().gap(px(8.0));
    for profile in &card.profiles {
        let is_active = active_profile.as_deref() == Some(profile.name.as_str());
        let available = profile.available;
        let profile_name = profile.name.clone();
        let on_click_card = card_id.clone();
        let on_click = cx.listener(
            move |app: &mut SwaraApp,
                  _: &ClickEvent,
                  _: &mut Window,
                  cx: &mut Context<SwaraApp>| {
                app.set_card_profile(&on_click_card, &profile_name, cx);
            },
        );
        let chip = div()
            .id(format!("card-profile-{}-{}", card.id, profile.name))
            .flex()
            .items_center()
            .h(px(28.0))
            .px(px(10.0))
            .rounded(px(8.0))
            .bg(if is_active {
                accent.opacity(0.16)
            } else {
                theme::surface_raised()
            })
            .border_1()
            .border_color(if is_active {
                accent.opacity(0.5)
            } else {
                theme::border()
            })
            .text_color(if !available {
                theme::text_faint()
            } else if is_active {
                accent
            } else {
                theme::text_muted()
            })
            .text_size(px(12.0))
            .font_weight(FontWeight::MEDIUM)
            .when(available, |element| {
                element
                    .cursor_pointer()
                    .hover(move |style| style.border_color(accent.opacity(0.45)).text_color(accent))
            })
            .child(profile.description.clone());
        let chip = if available {
            chip.on_click(on_click)
        } else {
            chip
        };
        profiles = profiles.child(chip);
    }

    div()
        .flex()
        .flex_col()
        .gap(px(12.0))
        .p(px(18.0))
        .rounded(px(16.0))
        .bg(theme::surface())
        .border_1()
        .border_color(theme::border())
        .shadow_sm()
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(10.0))
                .child(
                    div()
                        .text_size(px(15.0))
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(card.name.clone()),
                )
                .when(card.is_bluetooth, |element| {
                    element.child(
                        div()
                            .h(px(22.0))
                            .px(px(8.0))
                            .flex()
                            .items_center()
                            .rounded_full()
                            .bg(accent.opacity(0.14))
                            .text_color(accent)
                            .text_size(px(10.0))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child("BLUETOOTH"),
                    )
                })
                .child(
                    div()
                        .text_size(px(11.0))
                        .text_color(theme::text_faint())
                        .child(card.id.clone()),
                ),
        )
        .child(
            div()
                .text_size(px(12.0))
                .text_color(theme::text_muted())
                .child(card.description.clone()),
        )
        .child(profiles)
}

fn device_count(count: usize) -> String {
    let suffix = if count == 1 { "" } else { "s" };
    format!("{count} device{suffix}")
}

fn card_count(count: usize) -> String {
    let suffix = if count == 1 { "" } else { "s" };
    format!("{count} card{suffix}")
}

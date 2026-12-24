use gpui::{
    App, ClickEvent, Div, ElementId, FontWeight, Rgba, Stateful, Window, div, prelude::*, px, svg,
};

use crate::ui::theme;

pub fn mute_button(
    id: impl Into<ElementId>,
    muted: bool,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let icon_path = if muted {
        "icons/mute.svg"
    } else {
        "icons/volume.svg"
    };
    let foreground = if muted {
        theme::danger()
    } else {
        theme::text_muted()
    };
    let background = if muted {
        theme::danger().opacity(0.14)
    } else {
        theme::surface_raised()
    };
    let border = if muted {
        theme::danger().opacity(0.35)
    } else {
        theme::border()
    };
    let hover_background = if muted {
        theme::danger().opacity(0.2)
    } else {
        theme::surface_hover()
    };
    let label = if muted { "Unmute" } else { "Mute" };

    div()
        .id(id)
        .flex()
        .items_center()
        .justify_center()
        .gap(px(6.0))
        .w(px(92.0))
        .h(px(34.0))
        .rounded(px(10.0))
        .bg(background)
        .border_1()
        .border_color(border)
        .text_color(foreground)
        .cursor_pointer()
        .hover(move |style| style.bg(hover_background))
        .on_click(on_click)
        .child(svg().path(icon_path).size(px(15.0)).text_color(foreground))
        .child(
            div()
                .text_size(px(12.0))
                .font_weight(FontWeight::MEDIUM)
                .child(label),
        )
}

pub fn pill_button(
    id: impl Into<ElementId>,
    label: impl Into<String>,
    accent: Rgba,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    div()
        .id(id)
        .flex()
        .items_center()
        .justify_center()
        .h(px(30.0))
        .px(px(12.0))
        .rounded(px(9.0))
        .bg(theme::surface_raised())
        .border_1()
        .border_color(theme::border())
        .text_color(theme::text_muted())
        .text_size(px(12.0))
        .font_weight(FontWeight::MEDIUM)
        .cursor_pointer()
        .hover(move |style| {
            style
                .bg(accent.opacity(0.16))
                .border_color(accent.opacity(0.45))
                .text_color(accent)
        })
        .on_click(on_click)
        .child(label.into())
}

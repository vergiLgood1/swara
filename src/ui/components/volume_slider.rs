use std::cell::Cell;
use std::rc::Rc;

use gpui::{
    App, Bounds, Div, ElementId, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, Pixels,
    Rgba, Stateful, Window, canvas, div, prelude::*, px,
};

use crate::ui::theme;

pub const SLIDER_WIDTH: f32 = 220.0;
const SLIDER_HEIGHT: f32 = 24.0;
const TRACK_HEIGHT: f32 = 6.0;
const THUMB_SIZE: f32 = 14.0;

#[derive(Clone, Default)]
pub struct SliderHandle {
    bounds: Rc<Cell<Option<Bounds<Pixels>>>>,
}

impl SliderHandle {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn value_at(&self, x: Pixels) -> Option<f32> {
        let bounds = self.bounds.get()?;
        let width = f32::from(bounds.size.width);
        if width <= 0.0 {
            return None;
        }
        let offset = f32::from(x) - f32::from(bounds.origin.x);
        Some((offset / width).clamp(0.0, 1.0))
    }
}

pub type MouseUpCallback = Rc<dyn Fn(&MouseUpEvent, &mut Window, &mut App) + 'static>;

pub struct SliderHandlers<D, M, U> {
    pub on_down: D,
    pub on_move: M,
    pub on_up: U,
}

pub fn volume_slider<D, M, U>(
    id: impl Into<ElementId>,
    value: f32,
    accent: Rgba,
    muted: bool,
    handle: &SliderHandle,
    handlers: SliderHandlers<D, M, U>,
) -> Stateful<Div>
where
    D: Fn(&MouseDownEvent, &mut Window, &mut App) + 'static,
    M: Fn(&MouseMoveEvent, &mut Window, &mut App) + 'static,
    U: Fn(&MouseUpEvent, &mut Window, &mut App) + 'static,
{
    let SliderHandlers {
        on_down,
        on_move,
        on_up,
    } = handlers;
    let value = value.clamp(0.0, 1.0);
    let fill_color = if muted { theme::text_faint() } else { accent };
    let fill_width = value * SLIDER_WIDTH;
    let thumb_left = (fill_width - THUMB_SIZE / 2.0).clamp(0.0, SLIDER_WIDTH - THUMB_SIZE);
    let track_bounds = handle.clone();
    let on_up: MouseUpCallback = Rc::new(on_up);
    let on_up_out = on_up.clone();

    div()
        .id(id)
        .relative()
        .w(px(SLIDER_WIDTH))
        .h(px(SLIDER_HEIGHT))
        .cursor_pointer()
        .on_mouse_down(MouseButton::Left, on_down)
        .on_mouse_move(on_move)
        .on_mouse_up(MouseButton::Left, move |event, window, cx| {
            on_up(event, window, cx)
        })
        .on_mouse_up_out(MouseButton::Left, move |event, window, cx| {
            on_up_out(event, window, cx)
        })
        .child(
            canvas(
                move |bounds, _window, _cx| {
                    track_bounds.bounds.set(Some(bounds));
                },
                |_bounds, _state, _window, _cx| {},
            )
            .absolute()
            .top(px(0.0))
            .left(px(0.0))
            .w(px(SLIDER_WIDTH))
            .h(px(SLIDER_HEIGHT)),
        )
        .child(
            div()
                .absolute()
                .top(px((SLIDER_HEIGHT - TRACK_HEIGHT) / 2.0))
                .left(px(0.0))
                .w(px(SLIDER_WIDTH))
                .h(px(TRACK_HEIGHT))
                .rounded_full()
                .bg(theme::track()),
        )
        .child(
            div()
                .absolute()
                .top(px((SLIDER_HEIGHT - TRACK_HEIGHT) / 2.0))
                .left(px(0.0))
                .w(px(fill_width))
                .h(px(TRACK_HEIGHT))
                .rounded_full()
                .bg(fill_color),
        )
        .child(
            div()
                .absolute()
                .top(px((SLIDER_HEIGHT - THUMB_SIZE) / 2.0))
                .left(px(thumb_left))
                .size(px(THUMB_SIZE))
                .rounded_full()
                .bg(gpui::white())
                .border_2()
                .border_color(fill_color)
                .shadow_sm(),
        )
}

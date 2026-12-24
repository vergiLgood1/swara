use gpui::{
    App, Bounds, KeyBinding, TitlebarOptions, WindowBounds, WindowOptions, prelude::*, px, size,
};
use gpui_platform::application;

use swara::app::{Quit, SwaraApp};
use swara::assets::Assets;

fn main() {
    application().with_assets(Assets).run(|cx: &mut App| {
        cx.on_action(|_: &Quit, cx| cx.quit());
        cx.bind_keys([KeyBinding::new("ctrl-q", Quit, None)]);

        let bounds = Bounds::centered(None, size(px(1040.0), px(760.0)), cx);
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            titlebar: Some(TitlebarOptions {
                title: Some("Swara".into()),
                appears_transparent: false,
                ..Default::default()
            }),
            app_id: Some("swara".to_string()),
            window_min_size: Some(size(px(820.0), px(580.0))),
            is_resizable: true,
            ..Default::default()
        };

        cx.open_window(options, |_, cx| cx.new(|_| SwaraApp::new()))
            .detach_and_log_err(cx);
        cx.activate(true);
    });
}

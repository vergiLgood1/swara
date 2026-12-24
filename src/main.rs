use gpui::{
    App, Bounds, KeyBinding, TitlebarOptions, WindowBounds, WindowOptions, prelude::*, px, size,
};
use gpui_platform::application;

use swara::app::{
    NextTab, PrevTab, Quit, Refresh, ShowDevices, ShowPlayback, ShowRecording, ShowSettings,
    SwaraApp,
};
use swara::assets::Assets;

fn main() {
    application().with_assets(Assets).run(|cx: &mut App| {
        cx.on_action(|_: &Quit, cx| cx.quit());
        cx.bind_keys([
            KeyBinding::new("ctrl-q", Quit, None),
            KeyBinding::new("ctrl-r", Refresh, None),
            KeyBinding::new("f5", Refresh, None),
            KeyBinding::new("ctrl-tab", NextTab, None),
            KeyBinding::new("ctrl-shift-tab", PrevTab, None),
            KeyBinding::new("ctrl-1", ShowPlayback, None),
            KeyBinding::new("ctrl-2", ShowRecording, None),
            KeyBinding::new("ctrl-3", ShowDevices, None),
            KeyBinding::new("ctrl-4", ShowSettings, None),
        ]);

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

        cx.open_window(options, |window, cx| {
            let app = cx.new(SwaraApp::new);
            app.update(cx, |app, cx| app.focus(window, cx));
            app
        })
        .detach_and_log_err(cx);
        cx.activate(true);
    });
}

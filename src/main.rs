use gpui::{
    App, Bounds, KeyBinding, TitlebarOptions, WindowBounds, WindowOptions, prelude::*, px, size,
};
use gpui_platform::application;

use swara::app::{
    NextTab, PrevTab, Quit, Refresh, ShowDevices, ShowDsp, ShowHistory, ShowPlayback,
    ShowRecording, ShowSettings, SwaraApp,
};
use swara::assets::Assets;
use swara::integration::{
    IpcCommand, hyprland_shortcut_config, send_command, write_hyprland_snippet,
};

fn main() {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    if !args.is_empty() {
        std::process::exit(run_cli(&args));
    }
    run_gui();
}

fn run_gui() {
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
            KeyBinding::new("ctrl-4", ShowDsp, None),
            KeyBinding::new("ctrl-5", ShowHistory, None),
            KeyBinding::new("ctrl-6", ShowSettings, None),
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

fn run_cli(args: &[String]) -> i32 {
    match args.first().map(String::as_str) {
        Some("-h" | "--help" | "help") => {
            println!("{}", help_text());
            return 0;
        }
        Some("-V" | "--version") => {
            println!("swara {}", env!("CARGO_PKG_VERSION"));
            return 0;
        }
        Some("shortcuts") => {
            return run_shortcuts_cli(&args[1..]);
        }
        _ => {}
    }

    let line = args.join(" ");
    if let Err(error) = IpcCommand::parse(&line) {
        eprintln!("error: {error}");
        return 2;
    }
    match send_command(&line) {
        Ok(reply) => {
            if let Some(error) = reply.strip_prefix("error:") {
                eprintln!("error:{error}");
                1
            } else {
                println!("{reply}");
                0
            }
        }
        Err(error) => {
            eprintln!("error: {error}");
            1
        }
    }
}

fn run_shortcuts_cli(args: &[String]) -> i32 {
    match args.first().map(String::as_str) {
        Some("print") => {
            print!("{}", hyprland_shortcut_config());
            0
        }
        Some("write") => match write_hyprland_snippet() {
            Ok(path) => {
                println!("Wrote Hyprland shortcut bindings to {}", path.display());
                println!(
                    "Add this line to hyprland.conf: source = {}",
                    path.display()
                );
                0
            }
            Err(error) => {
                eprintln!("error: cannot write Hyprland shortcut bindings: {error}");
                1
            }
        },
        _ => {
            eprintln!("error: usage: swara shortcuts <print|write>");
            2
        }
    }
}

fn help_text() -> &'static str {
    "swara — native Linux audio control

Usage:
  swara                          Open the graphical application
  swara <command> [arguments]    Control a running Swara instance over IPC

Commands:
  show                           Focus the running Swara window
  status                         Show active profile, DSP, and default output
  mute                           Toggle mute on the default output
  volume up | volume down        Adjust default output volume by 5%
  output list                    List output devices
  output set <device-id>         Set the default output device
  profile next                   Cycle audio profiles
  profile set <profile>          Set flat, gaming, music, voice, or movie
  dsp on | dsp off               Enable or bypass DSP processing
  eq <band> <gain-db>            Set equalizer band 0-9 gain in dB (-12 to 12)
  effects bass <gain-db>         Set bass boost in dB (0 to 12)
  effects clarity <gain-db>      Set clarity boost in dB (0 to 12)
  history                        Show recorded device and stream history
  quit                           Ask Swara to exit
  shortcuts print                Print Hyprland key bindings
  shortcuts write                Write Hyprland key bindings snippet
  help                           Show this help

Options:
  -h, --help                     Show this help
  -V, --version                  Show version"
}

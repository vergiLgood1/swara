pub mod ipc;
pub mod shortcuts;
pub mod tray;

pub use ipc::{IpcCommand, IpcError, IpcRequest, IpcServer, ipc_socket_path, send_command};
pub use shortcuts::{
    SHORTCUTS, hyprland_detected, hyprland_shortcut_config, hyprland_snippet_path,
    write_hyprland_snippet,
};
pub use tray::TrayController;

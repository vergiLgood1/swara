use std::fmt;

use async_channel::Sender;
use ksni::blocking::{Handle, TrayMethods};
use ksni::menu::{MenuItem, StandardItem, SubMenu};
use ksni::{Orientation, Tray};

use super::ipc::IpcCommand;

pub struct SwaraTray {
    actions: Sender<IpcCommand>,
}

impl SwaraTray {
    fn new(actions: Sender<IpcCommand>) -> Self {
        Self { actions }
    }

    fn send(&self, command: IpcCommand) {
        let _ = self.actions.try_send(command);
    }
}

impl Tray for SwaraTray {
    fn id(&self) -> String {
        "swara".to_string()
    }

    fn category(&self) -> ksni::Category {
        ksni::Category::ApplicationStatus
    }

    fn title(&self) -> String {
        "Swara".to_string()
    }

    fn icon_name(&self) -> String {
        "multimedia-volume-control".to_string()
    }

    fn tool_tip(&self) -> ksni::ToolTip {
        ksni::ToolTip {
            title: "Swara".to_string(),
            description: "Linux audio control".to_string(),
            ..Default::default()
        }
    }

    fn activate(&mut self, _x: i32, _y: i32) {
        self.send(IpcCommand::Show);
    }

    fn scroll(&mut self, delta: i32, _orientation: Orientation) {
        if delta > 0 {
            self.send(IpcCommand::VolumeUp);
        } else if delta < 0 {
            self.send(IpcCommand::VolumeDown);
        }
    }

    fn menu(&self) -> Vec<MenuItem<Self>> {
        let mut items = vec![
            StandardItem {
                label: "Open Swara".to_string(),
                icon_name: "audio-volume-high".to_string(),
                activate: Box::new(|tray: &mut Self| tray.send(IpcCommand::Show)),
                ..Default::default()
            }
            .into(),
            MenuItem::Separator,
            StandardItem {
                label: "Volume up".to_string(),
                icon_name: "audio-volume-high".to_string(),
                activate: Box::new(|tray: &mut Self| tray.send(IpcCommand::VolumeUp)),
                ..Default::default()
            }
            .into(),
            StandardItem {
                label: "Volume down".to_string(),
                icon_name: "audio-volume-low".to_string(),
                activate: Box::new(|tray: &mut Self| tray.send(IpcCommand::VolumeDown)),
                ..Default::default()
            }
            .into(),
            StandardItem {
                label: "Toggle mute".to_string(),
                icon_name: "audio-volume-muted".to_string(),
                activate: Box::new(|tray: &mut Self| tray.send(IpcCommand::ToggleMute)),
                ..Default::default()
            }
            .into(),
        ];

        let profiles = crate::dsp::AudioProfile::ALL
            .into_iter()
            .map(|profile| {
                StandardItem {
                    label: profile.label().to_string(),
                    activate: Box::new(move |tray: &mut Self| {
                        tray.send(IpcCommand::ProfileSet {
                            profile: profile.label().to_ascii_lowercase(),
                        });
                    }),
                    ..Default::default()
                }
                .into()
            })
            .collect::<Vec<MenuItem<Self>>>();
        items.push(
            SubMenu {
                label: "Audio profiles".to_string(),
                submenu: profiles,
                ..Default::default()
            }
            .into(),
        );

        items.push(MenuItem::Separator);
        items.push(
            StandardItem {
                label: "Quit Swara".to_string(),
                icon_name: "application-exit".to_string(),
                activate: Box::new(|tray: &mut Self| tray.send(IpcCommand::Quit)),
                ..Default::default()
            }
            .into(),
        );
        items
    }
}

pub struct TrayController {
    handle: Option<Handle<SwaraTray>>,
    last_error: Option<String>,
}

impl TrayController {
    pub fn new() -> Self {
        Self {
            handle: None,
            last_error: None,
        }
    }

    pub fn start(&mut self, actions: Sender<IpcCommand>) {
        if self.handle.is_some() {
            return;
        }
        match SwaraTray::new(actions).assume_sni_available(true).spawn() {
            Ok(handle) => {
                self.handle = Some(handle);
                self.last_error = None;
            }
            Err(error) => {
                self.last_error = Some(error.to_string());
            }
        }
    }

    pub fn stop(&mut self) {
        if let Some(handle) = self.handle.take() {
            handle.shutdown();
        }
    }

    pub fn is_running(&self) -> bool {
        self.handle
            .as_ref()
            .is_some_and(|handle| !handle.is_closed())
    }

    pub fn last_error(&self) -> Option<&str> {
        self.last_error.as_deref()
    }
}

impl Default for TrayController {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for TrayController {
    fn drop(&mut self) {
        self.stop();
    }
}

impl fmt::Debug for SwaraTray {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SwaraTray").finish_non_exhaustive()
    }
}

#[cfg(test)]
mod tests {
    use super::SwaraTray;
    use ksni::Tray;
    use ksni::menu::MenuItem;

    #[test]
    fn tray_menu_exposes_audio_actions() {
        let (tx, _rx) = async_channel::unbounded();
        let tray = SwaraTray::new(tx);
        let menu = tray.menu();
        assert!(menu.len() >= 5);
        assert!(menu.iter().any(|item| matches!(item, MenuItem::SubMenu(_))));
        assert_eq!(tray.id(), "swara");
    }
}

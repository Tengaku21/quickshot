use global_hotkey::{GlobalHotKeyManager, hotkey::HotKey};
use quickshot_core::structs::Config;
use quickshot_overlay::OverlaySession;
use quickshot_settings::SettingsState;
use softbuffer::Surface;
use std::sync::Arc;
use tray_icon::TrayIcon;
use tray_icon::menu::MenuId;
use winit::keyboard::ModifiersState;
use winit::window::Window;

#[derive(Debug, Clone)]
pub enum AppEvent {
    Capture,
    OpenSettings,
    OpenFolder,
    Exit,
}

pub struct TrayController {
    pub icon: TrayIcon,
    pub id_capture: MenuId,
    pub id_open_folder: MenuId,
    pub id_settings: MenuId,
    pub id_exit: MenuId,
}

pub struct OverlayWindow {
    pub window: Arc<Window>,
    pub surface: Surface<Arc<Window>, Arc<Window>>,
    pub session: OverlaySession,
    pub cursor_pos: (i32, i32),
}

pub struct SettingsWindow {
    pub window: Arc<Window>,
    pub surface: Surface<Arc<Window>, Arc<Window>>,
    pub state: SettingsState,
    pub cursor_pos: (i32, i32),
}

pub struct QuickshotApp {
    pub config: Config,
    pub hotkey_manager: GlobalHotKeyManager,
    pub current_hotkey: Option<HotKey>,
    pub tray: TrayController,
    pub modifiers: ModifiersState,
    pub overlay: Option<OverlayWindow>,
    pub settings: Option<SettingsWindow>,
}

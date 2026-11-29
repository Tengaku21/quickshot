use crate::app::structs::TrayController;
use crate::app::tray::icon::create_tray_icon;
use tray_icon::TrayIconBuilder;
use tray_icon::menu::{Menu, MenuItem, PredefinedMenuItem};

pub fn build_tray(hotkey_label: &str) -> Result<TrayController, String> {
    let item_capture = MenuItem::new("Take Screenshot", true, None);
    let item_folder = MenuItem::new("Open Screenshots Folder", true, None);
    let item_settings = MenuItem::new("Settings...", true, None);
    let item_exit = MenuItem::new("Exit", true, None);

    let menu = Menu::new();
    let _ = menu.append(&item_capture);
    let _ = menu.append(&item_folder);
    let _ = menu.append(&item_settings);
    let _ = menu.append(&PredefinedMenuItem::separator());
    let _ = menu.append(&item_exit);

    let icon = create_tray_icon()?;
    let tooltip = format!("Quickshot ({hotkey_label}) â€” Click to capture");

    let tray = TrayIconBuilder::new()
        .with_menu(Box::new(menu))
        .with_menu_on_left_click(false)
        .with_tooltip(tooltip)
        .with_icon(icon)
        .build()
        .map_err(|e| format!("Failed to create system tray icon: {e}"))?;

    Ok(TrayController {
        icon: tray,
        id_capture: item_capture.id().clone(),
        id_open_folder: item_folder.id().clone(),
        id_settings: item_settings.id().clone(),
        id_exit: item_exit.id().clone(),
    })
}

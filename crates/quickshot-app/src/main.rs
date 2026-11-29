// Hide the Windows console window on launch
#![windows_subsystem = "windows"]

mod app;
mod handlers;
mod helpers;
mod structs;
mod tray;

use global_hotkey::{GlobalHotKeyEvent, GlobalHotKeyManager, HotKeyState};
use quickshot_core::config::load_config;
use quickshot_core::helpers::hotkey::to_global_hotkey;
use single_instance::SingleInstance;
use structs::{AppEvent, QuickshotApp};
use tray::build_tray;
use tray_icon::menu::MenuEvent;
use tray_icon::{MouseButton, MouseButtonState, TrayIconEvent};
use winit::event_loop::{ControlFlow, EventLoop};
use winit::keyboard::ModifiersState;

fn main() {
    let instance = match SingleInstance::new("quickshot_single_instance_lock") {
        Ok(i) if i.is_single() => i,
        _ => return,
    };
    // Hold the lock until main() exits so a second instance can't start
    let _keep_alive = instance;

    let Ok(event_loop) = EventLoop::<AppEvent>::with_user_event().build() else {
        return;
    };
    event_loop.set_control_flow(ControlFlow::Wait);

    let config = load_config();
    let Ok(hotkey_manager) = GlobalHotKeyManager::new() else {
        return;
    };
    let current_hotkey = to_global_hotkey(&config.hotkey)
        .ok()
        .and_then(|hk| hotkey_manager.register(hk).ok().map(|()| hk));

    let Ok(tray) = build_tray(&config.hotkey.display()) else {
        return;
    };

    let proxy_hk = event_loop.create_proxy();
    GlobalHotKeyEvent::set_event_handler(Some(move |ev: GlobalHotKeyEvent| {
        if ev.state == HotKeyState::Pressed {
            let _ = proxy_hk.send_event(AppEvent::Capture);
        }
    }));

    let proxy_tray = event_loop.create_proxy();
    TrayIconEvent::set_event_handler(Some(move |ev: TrayIconEvent| {
        if let TrayIconEvent::Click {
            button: MouseButton::Left,
            button_state: MouseButtonState::Up,
            ..
        } = ev
        {
            let _ = proxy_tray.send_event(AppEvent::Capture);
        }
    }));

    let proxy_menu = event_loop.create_proxy();
    let (id_cap, id_dir, id_set, id_exit) = (
        tray.id_capture.clone(),
        tray.id_open_folder.clone(),
        tray.id_settings.clone(),
        tray.id_exit.clone(),
    );
    MenuEvent::set_event_handler(Some(move |ev: MenuEvent| {
        if ev.id == id_cap {
            let _ = proxy_menu.send_event(AppEvent::Capture);
        } else if ev.id == id_dir {
            let _ = proxy_menu.send_event(AppEvent::OpenFolder);
        } else if ev.id == id_set {
            let _ = proxy_menu.send_event(AppEvent::OpenSettings);
        } else if ev.id == id_exit {
            let _ = proxy_menu.send_event(AppEvent::Exit);
        }
    }));

    let mut app = QuickshotApp {
        config,
        hotkey_manager,
        current_hotkey,
        tray,
        modifiers: ModifiersState::empty(),
        overlay: None,
        settings: None,
    };

    let _ = event_loop.run_app(&mut app);
}

use crate::app::handlers::overlay::handle_overlay_event;
use crate::app::handlers::settings::handle_settings_event;
use crate::app::helpers::window::create_surface_window;
use crate::app::structs::{AppEvent, OverlayWindow, QuickshotApp, SettingsWindow};
use crate::app::tray::icon::create_window_icon;
use crate::capture::{capture_virtual_screen, open_folder_in_explorer};
use crate::core::config::save_config;
use crate::core::helpers::hotkey::to_global_hotkey;
use crate::core::structs::Config;
use crate::overlay::OverlaySession;
use crate::settings::{SETTINGS_HEIGHT, SETTINGS_WIDTH, SettingsEvent, SettingsState};
use winit::application::ApplicationHandler;
use winit::dpi::{LogicalSize, PhysicalPosition, PhysicalSize};
use winit::event::WindowEvent;
use winit::event_loop::ActiveEventLoop;
use winit::platform::windows::{CornerPreference, WindowAttributesExtWindows};
use winit::window::{Window, WindowId, WindowLevel};

impl QuickshotApp {
    fn open_overlay(&mut self, event_loop: &ActiveEventLoop) {
        if self.overlay.is_some() {
            return;
        }
        let Ok(screen) = capture_virtual_screen() else {
            return;
        };
        let (ox, oy, w, h) = (screen.origin_x, screen.origin_y, screen.width(), screen.height());

        let attrs = Window::default_attributes()
            .with_title("Quickshot Overlay")
            .with_decorations(false)
            .with_resizable(false)
            .with_skip_taskbar(true)
            .with_undecorated_shadow(false)
            .with_corner_preference(CornerPreference::DoNotRound)
            .with_window_level(WindowLevel::AlwaysOnTop)
            .with_position(PhysicalPosition::new(ox, oy))
            .with_inner_size(PhysicalSize::new(w, h));

        let mut session = OverlaySession::new(screen, self.config.clone());
        let Some((window, surface)) = create_surface_window(
            event_loop,
            attrs,
            Some((ox, oy, w, h)),
            true,
            |buf, _, _, _| session.render_into(buf),
        ) else {
            return;
        };

        self.overlay = Some(OverlayWindow {
            window,
            surface,
            session,
            cursor_pos: (0, 0),
        });
    }

    fn open_settings(&mut self, event_loop: &ActiveEventLoop) {
        if let Some(ref sw) = self.settings {
            sw.window.focus_window();
            return;
        }

        let mut attrs = Window::default_attributes()
            .with_title("Quickshot Settings")
            .with_resizable(false)
            .with_inner_size(LogicalSize::new(SETTINGS_WIDTH, SETTINGS_HEIGHT));
        if let Some(icon) = create_window_icon() {
            attrs = attrs.with_window_icon(Some(icon));
        }

        let state = SettingsState::from_config(&self.config);
        let Some((window, surface)) = create_surface_window(
            event_loop,
            attrs,
            None,
            false,
            |buf, w, h, scale| state.render_into(buf, w, h, scale),
        ) else {
            return;
        };

        self.settings = Some(SettingsWindow {
            window,
            surface,
            state,
            cursor_pos: (0, 0),
        });
    }

    fn apply_saved_config(&mut self, new_cfg: Config) -> Result<(), String> {
        let new_hk = to_global_hotkey(&new_cfg.hotkey)?;
        if self.current_hotkey != Some(new_hk) {
            self.hotkey_manager
                .register(new_hk)
                .map_err(|e| format!("Could not register hotkey: {e}"))?;
            if let Some(old_hk) = self.current_hotkey.replace(new_hk) {
                let _ = self.hotkey_manager.unregister(old_hk);
            }
        }

        let _ = save_config(&new_cfg);
        let _ = self.tray.icon.set_tooltip(Some(format!(
            "Quickshot ({}) â€” Click to capture",
            new_cfg.hotkey.display()
        )));
        self.config = new_cfg;
        Ok(())
    }
}

impl ApplicationHandler<AppEvent> for QuickshotApp {
    fn resumed(&mut self, _event_loop: &ActiveEventLoop) {}

    fn user_event(&mut self, event_loop: &ActiveEventLoop, event: AppEvent) {
        match event {
            AppEvent::Capture => self.open_overlay(event_loop),
            AppEvent::OpenSettings => self.open_settings(event_loop),
            AppEvent::OpenFolder => open_folder_in_explorer(&self.config.save_dir),
            AppEvent::Exit => {
                self.overlay = None;
                self.settings = None;
                event_loop.exit();
            }
        }
    }

    fn window_event(
        &mut self,
        _event_loop: &ActiveEventLoop,
        window_id: WindowId,
        event: WindowEvent,
    ) {
        if let WindowEvent::ModifiersChanged(mods) = event {
            self.modifiers = mods.state();
            return;
        }

        if self.overlay.as_ref().is_some_and(|o| o.window.id() == window_id) {
            let close = self
                .overlay
                .as_mut()
                .is_some_and(|ov| handle_overlay_event(ov, event, self.modifiers));
            if close {
                self.overlay = None;
            }
            return;
        }

        if self.settings.as_ref().is_some_and(|s| s.window.id() == window_id) {
            let result = self
                .settings
                .as_mut()
                .and_then(|sw| handle_settings_event(sw, event, self.modifiers));

            if let Some(ev) = result {
                match ev {
                    SettingsEvent::Saved(new_cfg) => match self.apply_saved_config(new_cfg) {
                        Ok(()) => self.settings = None,
                        Err(err) => {
                            if let Some(ref mut sw) = self.settings {
                                sw.state.status_error = Some(err);
                                sw.window.request_redraw();
                            }
                        }
                    },
                    SettingsEvent::Closed => self.settings = None,
                }
            }
        }
    }
}

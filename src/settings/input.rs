use crate::settings::structs::{CONTROLS, ControlId, SettingsEvent, SettingsState};
use crate::capture::open_folder_in_explorer;
use crate::core::helpers::hotkey::{char_to_layout_code_name, to_global_hotkey};
use crate::core::structs::HotkeySpec;
use winit::keyboard::{Key, KeyCode, ModifiersState, NamedKey, PhysicalKey};

impl SettingsState {
    pub fn on_mouse_move(&mut self, x: i32, y: i32) -> bool {
        let next = CONTROLS.iter().find(|c| c.contains(x, y)).map(|c| c.id);
        if next != self.hovered {
            self.hovered = next;
            true
        } else {
            false
        }
    }

    pub fn on_click(&mut self, x: i32, y: i32) -> Option<SettingsEvent> {
        let Some(hit) = CONTROLS.iter().find(|c| c.contains(x, y)) else {
            self.recording_hotkey = false;
            return None;
        };

        if hit.id != ControlId::HotkeyBox {
            self.recording_hotkey = false;
        }

        match hit.id {
            ControlId::HotkeyBox => {
                self.recording_hotkey = !self.recording_hotkey;
                None
            }
            ControlId::BrowseFolder => {
                if let Some(folder) = rfd::FileDialog::new().pick_folder() {
                    self.draft.save_dir = folder;
                }
                None
            }
            ControlId::ToggleAutoCopy => {
                self.draft.auto_copy_on_save = !self.draft.auto_copy_on_save;
                None
            }
            ControlId::OpenFolder => {
                open_folder_in_explorer(&self.draft.save_dir);
                None
            }
            ControlId::Save => Some(SettingsEvent::Saved(self.draft.clone())),
            ControlId::Cancel => Some(SettingsEvent::Closed),
        }
    }

    pub fn on_key_press(
        &mut self,
        physical_key: PhysicalKey,
        logical_key: &Key,
        mods: ModifiersState,
    ) -> bool {
        if !self.recording_hotkey {
            return false;
        }
        if *logical_key == Key::Named(NamedKey::Escape) {
            self.draft.hotkey = HotkeySpec::default();
            self.recording_hotkey = false;
            self.status_error = None;
            return true;
        }
        let PhysicalKey::Code(code) = physical_key else {
            return false;
        };
        if is_modifier_code(code) {
            return false;
        }

        let label = match logical_key {
            Key::Character(s) if !s.chars().any(|c| c.is_control()) => Some(s.to_uppercase()),
            _ => None,
        };

        let code_name = match logical_key {
            Key::Character(s) => s
                .chars()
                .next()
                .and_then(char_to_layout_code_name)
                .map(str::to_string)
                .unwrap_or_else(|| format!("{code:?}")),
            _ => format!("{code:?}"),
        };

        let candidate = HotkeySpec {
            ctrl: mods.control_key(),
            alt: mods.alt_key(),
            shift: mods.shift_key(),
            super_key: mods.super_key(),
            key: code_name,
            label,
        };

        if to_global_hotkey(&candidate).is_ok() {
            self.draft.hotkey = candidate;
            self.recording_hotkey = false;
            self.status_error = None;
            return true;
        }
        false
    }
}

fn is_modifier_code(code: KeyCode) -> bool {
    matches!(
        code,
        KeyCode::ControlLeft
            | KeyCode::ControlRight
            | KeyCode::ShiftLeft
            | KeyCode::ShiftRight
            | KeyCode::AltLeft
            | KeyCode::AltRight
            | KeyCode::SuperLeft
            | KeyCode::SuperRight
    )
}

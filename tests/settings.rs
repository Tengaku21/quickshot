use quickshot::core::structs::{Config, HotkeySpec};
use quickshot::settings::structs::{CONTROLS, ControlId};
use quickshot::settings::{SETTINGS_HEIGHT, SETTINGS_WIDTH, SettingsEvent, SettingsState};
use winit::keyboard::{Key, KeyCode, ModifiersState, NamedKey, PhysicalKey};

fn center_of(id: ControlId) -> (i32, i32) {
    let c = CONTROLS.iter().find(|c| c.id == id).expect("control exists");
    (c.x + c.w / 2, c.y + c.h / 2)
}

#[test]
fn toggle_auto_copy_and_save_or_cancel() {
    let mut state = SettingsState::from_config(&Config::default());
    assert!(state.draft.auto_copy_on_save);

    let (tx, ty) = center_of(ControlId::ToggleAutoCopy);
    assert!(state.on_mouse_move(tx, ty));
    assert_eq!(state.hovered, Some(ControlId::ToggleAutoCopy));
    assert!(state.on_click(tx, ty).is_none());
    assert!(!state.draft.auto_copy_on_save);

    let (sx, sy) = center_of(ControlId::Save);
    match state.on_click(sx, sy) {
        Some(SettingsEvent::Saved(cfg)) => assert!(!cfg.auto_copy_on_save),
        _ => panic!("expected Saved event"),
    }

    let (cx, cy) = center_of(ControlId::Cancel);
    assert!(matches!(state.on_click(cx, cy), Some(SettingsEvent::Closed)));
}

#[test]
fn hotkey_recording_captures_combo_and_resets_on_escape() {
    let mut state = SettingsState::from_config(&Config::default());
    let (hx, hy) = center_of(ControlId::HotkeyBox);

    state.on_click(hx, hy);
    assert!(state.recording_hotkey);

    assert!(state.on_key_press(
        PhysicalKey::Code(KeyCode::KeyK),
        &Key::Character("k".into()),
        ModifiersState::CONTROL | ModifiersState::SHIFT,
    ));
    assert!(!state.recording_hotkey);
    assert!(state.draft.hotkey.ctrl && state.draft.hotkey.shift);

    // Escape while recording resets to default PrintScreen
    state.on_click(hx, hy);
    assert!(state.on_key_press(
        PhysicalKey::Code(KeyCode::Escape),
        &Key::Named(NamedKey::Escape),
        ModifiersState::empty(),
    ));
    assert!(!state.recording_hotkey);
    assert_eq!(state.draft.hotkey, HotkeySpec::default());
}

#[test]
fn renders_at_multiple_dpi_scales() {
    let state = SettingsState::from_config(&Config::default());
    for scale in [1.0_f32, 1.25, 1.5, 2.0] {
        let w = (SETTINGS_WIDTH as f32 * scale).round() as u32;
        let h = (SETTINGS_HEIGHT as f32 * scale).round() as u32;
        let mut buf = vec![0u32; (w as usize) * (h as usize)];
        state.render_into(&mut buf, w, h, scale);
        assert!(buf.iter().any(|&px| px != 0));
    }
}

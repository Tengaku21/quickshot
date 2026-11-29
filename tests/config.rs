use quickshot::core::helpers::hotkey::to_global_hotkey;
use quickshot::core::structs::{Config, HotkeySpec};
use std::path::PathBuf;

#[test]
fn hotkey_display_formats_modifiers_and_keys() {
    let default_hk = HotkeySpec::default();
    assert_eq!(default_hk.display(), "PrintScreen");

    let combo = HotkeySpec {
        ctrl: true,
        alt: false,
        shift: true,
        super_key: false,
        key: "KeyS".to_string(),
        label: None,
    };
    assert_eq!(combo.display(), "Ctrl + Shift + S");

    let labeled = HotkeySpec {
        ctrl: true,
        alt: true,
        shift: false,
        super_key: false,
        key: "Backslash".to_string(),
        label: Some("#".to_string()),
    };
    assert_eq!(labeled.display(), "Ctrl + Alt + #");
}

#[test]
fn hotkey_parses_valid_and_rejects_unknown_keys() {
    assert!(to_global_hotkey(&HotkeySpec::default()).is_ok());

    let bad = HotkeySpec {
        key: "NotARealKey".to_string(),
        ..Default::default()
    };
    assert!(to_global_hotkey(&bad).is_err());
}

#[test]
fn config_round_trips_through_toml() {
    let cfg = Config {
        hotkey: HotkeySpec {
            ctrl: true,
            alt: false,
            shift: true,
            super_key: false,
            key: "Digit4".to_string(),
            label: None,
        },
        save_dir: PathBuf::from("screenshots"),
        auto_copy_on_save: false,
    };

    let serialized = toml::to_string_pretty(&cfg).expect("serialize config");
    let parsed: Config = toml::from_str(&serialized).expect("deserialize config");
    assert_eq!(parsed, cfg);
}

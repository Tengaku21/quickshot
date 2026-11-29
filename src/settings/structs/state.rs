use crate::core::structs::Config;
use crate::settings::structs::ControlId;

pub enum SettingsEvent {
    Saved(Config),
    Closed,
}

pub struct SettingsState {
    pub draft: Config,
    pub recording_hotkey: bool,
    pub status_error: Option<String>,
    pub hovered: Option<ControlId>,
}

impl SettingsState {
    pub fn from_config(config: &Config) -> Self {
        Self {
            draft: config.clone(),
            recording_hotkey: false,
            status_error: None,
            hovered: None,
        }
    }
}

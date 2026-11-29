use crate::core::structs::Config;
use directories::{ProjectDirs, UserDirs};
use std::fs;
use std::path::PathBuf;

pub fn default_save_dir() -> PathBuf {
    UserDirs::new()
        .and_then(|u| u.document_dir().map(|d| d.join("quickshot")))
        .unwrap_or_else(|| PathBuf::from("quickshot"))
}

pub fn config_file_path() -> PathBuf {
    ProjectDirs::from("", "", "quickshot")
        .map(|p| p.config_dir().join("config.toml"))
        .unwrap_or_else(|| PathBuf::from("config.toml"))
}

pub fn load_config() -> Config {
    let path = config_file_path();
    let cfg = match fs::read_to_string(&path) {
        Ok(text) => toml::from_str::<Config>(&text).unwrap_or_default(),
        Err(_) => {
            let default_cfg = Config::default();
            let _ = save_config(&default_cfg);
            default_cfg
        }
    };
    let _ = fs::create_dir_all(&cfg.save_dir);
    cfg
}

pub fn save_config(cfg: &Config) -> Result<(), String> {
    let path = config_file_path();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("Failed to create config dir: {e}"))?;
    }
    let _ = fs::create_dir_all(&cfg.save_dir);
    let content =
        toml::to_string_pretty(cfg).map_err(|e| format!("Failed to serialize config: {e}"))?;
    fs::write(&path, content).map_err(|e| format!("Failed to write config: {e}"))?;
    Ok(())
}

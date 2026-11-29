use std::fs;
use std::path::Path;
use std::process::Command;

pub fn open_folder_in_explorer(path: &Path) {
    let _ = fs::create_dir_all(path);
    let _ = open::that(path);
}

pub fn reveal_file_in_explorer(path: &Path) {
    let _ = Command::new("explorer")
        .arg(format!("/select,{}", path.display()))
        .spawn();
}

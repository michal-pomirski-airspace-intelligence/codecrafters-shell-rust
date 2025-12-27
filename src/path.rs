use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;

pub fn get_file_path(filename: &str) -> Option<PathBuf> {
    let path = std::env::var("PATH").unwrap_or_default();
    for directory in std::env::split_paths(&path) {
        let full_path = directory.join(filename);
        let metadata = match full_path.metadata() {
            Ok(m) => m,
            Err(_) => continue,
        };
        let is_executable = metadata.permissions().mode() & 0o111 != 0;
        if is_executable && full_path.is_file() {
            return Some(full_path);
        }
    }
    None
}

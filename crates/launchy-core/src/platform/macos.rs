use std::path::Path;

pub fn is_executable(path: &Path) -> bool {
    path.is_file()
}

pub fn app_name(game_title: &str) -> String {
    format!("{}.app", game_title)
}

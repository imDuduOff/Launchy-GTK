use std::path::Path;

pub fn is_executable(path: &Path) -> bool {
    path.is_file()
}

pub fn desktop_name(game_title: &str) -> String {
    format!(
        "launchy-{}.desktop",
        game_title.to_lowercase().replace(' ', "-")
    )
}

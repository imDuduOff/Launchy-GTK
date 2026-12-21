use std::path::Path;

pub fn is_executable(path: &Path) -> bool {
    path.is_file()
        && path
            .extension()
            .and_then(|extension| extension.to_str())
            .map(|extension| {
                matches!(
                    extension.to_ascii_lowercase().as_str(),
                    "exe" | "bat" | "cmd"
                )
            })
            .unwrap_or(false)
}

pub fn desktop_name(game_title: &str) -> String {
    format!(
        "launchy-{}.lnk",
        game_title.to_lowercase().replace(' ', "-")
    )
}

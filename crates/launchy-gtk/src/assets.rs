use launchy_core::model::Wallpaper;
use std::path::PathBuf;

pub fn asset_path(relative: &str) -> PathBuf {
    if let Ok(root) = std::env::var("LAUNCHY_ASSET_DIR") {
        return PathBuf::from(root).join(relative);
    }
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../assets")
        .join(relative)
}

pub fn logo_path() -> PathBuf {
    asset_path("icons/application/logo.svg")
}

pub fn wallpaper_path(wallpaper: Wallpaper) -> PathBuf {
    asset_path(&format!("wallpapers/{}", wallpaper.file_name()))
}

pub fn icon_path(category: &str, name: &str) -> PathBuf {
    asset_path(&format!("icons/{category}/{name}.svg"))
}

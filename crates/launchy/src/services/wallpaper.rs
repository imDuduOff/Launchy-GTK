use launchy_core::{AppConfig, LaunchyError, Result};
use std::path::{Path, PathBuf};

pub fn apply(config: &mut AppConfig, path: PathBuf) -> Result<()> {
    validate(path.as_path())?;
    config.wallpaper = Some(path);
    Ok(())
}

pub fn validate(path: &Path) -> Result<()> {
    let metadata = std::fs::metadata(path)?;
    if !metadata.is_file() {
        return Err(LaunchyError::Config(
            "the wallpaper is not a file".to_owned(),
        ));
    }
    let supported = path
        .extension()
        .and_then(|extension| extension.to_str())
        .map(|extension| {
            matches!(
                extension.to_ascii_lowercase().as_str(),
                "svg" | "png" | "jpg" | "jpeg" | "webp"
            )
        })
        .unwrap_or(false);
    if !supported {
        return Err(LaunchyError::Config(
            "choose an SVG, PNG, JPEG or WebP wallpaper".to_owned(),
        ));
    }
    Ok(())
}

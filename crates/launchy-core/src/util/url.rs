use crate::{LaunchyError, Result};
use std::path::Path;

pub fn validate_remote_id(remote_id: &str) -> Result<()> {
    let valid = !remote_id.is_empty()
        && remote_id != "."
        && remote_id != ".."
        && remote_id.chars().all(|character| {
            character.is_ascii_alphanumeric() || matches!(character, '-' | '_' | '.')
        });
    if valid {
        Ok(())
    } else {
        Err(LaunchyError::InvalidInput("invalid remote game id".into()))
    }
}

pub fn validate_file_name(file_name: &str) -> Result<()> {
    let valid = !file_name.is_empty()
        && file_name != "."
        && file_name != ".."
        && Path::new(file_name)
            .file_name()
            .and_then(|value| value.to_str())
            == Some(file_name)
        && !file_name.contains('/')
        && !file_name.contains('\\');
    if valid {
        Ok(())
    } else {
        Err(LaunchyError::InvalidInput(
            "invalid download file name".into(),
        ))
    }
}

pub fn game_url(base_url: &str, remote_id: &str) -> Result<String> {
    validate_remote_id(remote_id)?;
    Ok(format!(
        "{}/game/{}",
        base_url.trim_end_matches('/'),
        remote_id
    ))
}

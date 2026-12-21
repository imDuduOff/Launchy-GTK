use crate::{LaunchyError, Result};
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Executable {
    pub path: String,
}

impl Executable {
    pub fn new(path: impl Into<String>) -> Result<Self> {
        let path = path.into();
        if path.trim().is_empty() {
            return Err(LaunchyError::InvalidInput(
                "executable path is empty".into(),
            ));
        }
        if !Path::new(&path).is_file() {
            return Err(LaunchyError::InvalidInput(format!(
                "executable does not exist: {path}"
            )));
        }
        Ok(Self { path })
    }
}

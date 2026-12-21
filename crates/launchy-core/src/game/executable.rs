use super::Game;
use crate::{LaunchyError, Result};
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::Command;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LaunchRequest {
    pub program: PathBuf,
    pub args: Vec<OsString>,
    pub current_dir: Option<PathBuf>,
}

impl LaunchRequest {
    pub fn for_game(game: &Game) -> Result<Self> {
        let program = game.executable.clone().ok_or_else(|| {
            LaunchyError::InvalidGame("this game has no local executable".to_owned())
        })?;
        validate_executable(&program)?;
        let current_dir = program.parent().map(Path::to_path_buf);
        Ok(Self {
            program,
            args: Vec::new(),
            current_dir,
        })
    }

    pub fn with_args(mut self, args: impl IntoIterator<Item = OsString>) -> Self {
        self.args.extend(args);
        self
    }

    pub fn command(&self) -> Command {
        let mut command = Command::new(&self.program);
        command.args(&self.args);
        if let Some(current_dir) = &self.current_dir {
            command.current_dir(current_dir);
        }
        command
    }
}

pub fn validate_executable(path: &Path) -> Result<()> {
    let metadata = std::fs::metadata(path)?;
    if !metadata.is_file() {
        return Err(LaunchyError::InvalidGame(format!(
            "{} is not a file",
            path.display()
        )));
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        if metadata.permissions().mode() & 0o111 == 0 {
            return Err(LaunchyError::InvalidGame(format!(
                "{} is not executable",
                path.display()
            )));
        }
    }
    Ok(())
}

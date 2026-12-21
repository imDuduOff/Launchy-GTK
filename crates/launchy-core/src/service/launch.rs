use crate::model::Game;
use crate::platform::process;
use crate::{LaunchyError, Result};
use std::process::Child;

#[derive(Debug, Default, Clone, Copy)]
pub struct LaunchService;

impl LaunchService {
    pub fn launch(&self, game: &Game) -> Result<Child> {
        self.launch_with_args(game, &[])
    }

    pub fn launch_with_args(&self, game: &Game, args: &[String]) -> Result<Child> {
        let executable = game.executable.as_deref().ok_or_else(|| {
            LaunchyError::InvalidInput(format!("game {} is not installed", game.title))
        })?;
        process::spawn(executable, args, game.install_dir.as_deref())
    }
}

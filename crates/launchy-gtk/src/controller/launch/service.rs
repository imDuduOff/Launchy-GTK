use launchy_core::model::Game;
use launchy_core::service::LaunchService;
use launchy_core::Result;
use std::process::Child;

#[derive(Debug, Default, Clone, Copy)]
pub struct LaunchController {
    service: LaunchService,
}

impl LaunchController {
    pub fn launch(&self, game: &Game) -> Result<Child> {
        self.service.launch(game)
    }
}

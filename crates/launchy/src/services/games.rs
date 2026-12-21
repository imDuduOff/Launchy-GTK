use super::gamecheck;
use launchy_core::{AppConfig, AppPaths, Game, LaunchRequest};
use std::path::PathBuf;
use std::process::Child;
use std::time::{Duration, Instant};

pub struct RunningGame {
    child: Child,
    monitor: Option<Child>,
    started: Instant,
}

pub fn launch(
    game: &Game,
    config: &AppConfig,
    paths: &AppPaths,
) -> Result<RunningGame, Box<dyn std::error::Error>> {
    if gamecheck::block_path(paths, &game.id).exists() {
        return Err(format!(
            "GameCheck has blocked {} because of a critical diagnostic. Remove its block marker after reviewing the report.",
            game.id
        )
        .into());
    }
    let request = LaunchRequest::for_game(game)?;
    let mut child = request.command().spawn()?;
    let monitor = if config.gamecheck.enabled {
        std::fs::create_dir_all(paths.reports_dir())?;
        let events = paths
            .reports_dir()
            .join(format!("{}.events.jsonl", game.id));
        let report = paths
            .reports_dir()
            .join(format!("{}.report.jsonl", game.id));
        match gamecheck::spawn(&game.id, child.id(), &events, &report, &config.gamecheck) {
            Ok(monitor) => Some(monitor),
            Err(error) => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(Box::new(error));
            }
        }
    } else {
        None
    };
    Ok(RunningGame {
        child,
        monitor,
        started: Instant::now(),
    })
}

impl RunningGame {
    pub fn wait(mut self) -> std::io::Result<Duration> {
        let _status = self.child.wait()?;
        if let Some(mut monitor) = self.monitor.take() {
            let _ = monitor.wait();
        }
        Ok(self.started.elapsed())
    }

    pub fn stop(&mut self) {
        let _ = self.child.kill();
        if let Some(mut monitor) = self.monitor.take() {
            let _ = monitor.kill();
        }
    }
}

pub fn event_path(paths: &AppPaths, game_id: &str) -> PathBuf {
    paths.reports_dir().join(format!("{game_id}.events.jsonl"))
}

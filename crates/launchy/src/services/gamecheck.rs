use launchy_core::GameCheckConfig;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};

pub fn block_path(paths: &launchy_core::AppPaths, game_id: &str) -> PathBuf {
    paths.reports_dir().join(format!("{game_id}.blocked"))
}

pub fn clear_block(paths: &launchy_core::AppPaths, game_id: &str) -> std::io::Result<()> {
    let path = block_path(paths, game_id);
    if path.exists() {
        std::fs::remove_file(path)?;
    }
    Ok(())
}

pub fn binary() -> PathBuf {
    let sibling = std::env::current_exe()
        .ok()
        .and_then(|path| path.parent().map(|parent| parent.join("launchy-gamecheck")));
    match sibling {
        Some(path) if path.is_file() => path,
        _ => PathBuf::from("launchy-gamecheck"),
    }
}

pub fn spawn(
    game_id: &str,
    pid: u32,
    events: &Path,
    report: &Path,
    config: &GameCheckConfig,
) -> std::io::Result<Child> {
    let mut command = Command::new(binary());
    command
        .arg("--game-id")
        .arg(game_id)
        .arg("--pid")
        .arg(pid.to_string())
        .arg("--events")
        .arg(events)
        .arg("--report")
        .arg(report)
        .arg("--poll-ms")
        .arg(config.poll_interval_ms.to_string())
        .arg("--grace-ms")
        .arg(config.grace_period_ms.to_string());
    if !config.stop_on_minor {
        command.arg("--no-stop-minor");
    }
    if !config.stop_on_moderate {
        command.arg("--no-stop-moderate");
    }
    if !config.stop_on_critical {
        command.arg("--no-stop-critical");
    }
    command.stdout(Stdio::null()).stderr(Stdio::null());
    command.spawn()
}

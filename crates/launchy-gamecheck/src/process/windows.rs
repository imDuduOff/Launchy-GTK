use crate::{GameCheckError, Result};
use std::process::Command;

pub fn is_running(pid: u32) -> Result<bool> {
    let output = Command::new("tasklist")
        .args(["/FI", &format!("PID eq {pid}"), "/NH"])
        .output()?;
    if !output.status.success() {
        return Err(GameCheckError::Process(
            "tasklist could not inspect the process".to_owned(),
        ));
    }
    Ok(String::from_utf8_lossy(&output.stdout).contains(&pid.to_string()))
}

pub fn terminate(pid: u32) -> Result<()> {
    taskkill(pid, false)
}

pub fn kill(pid: u32) -> Result<()> {
    taskkill(pid, true)
}

fn taskkill(pid: u32, forced: bool) -> Result<()> {
    let mut command = Command::new("taskkill");
    command.args(["/PID", &pid.to_string(), "/T"]);
    if forced {
        command.arg("/F");
    }
    let status = command.status()?;
    if status.success() {
        return Ok(());
    }
    if is_running(pid)? {
        return Err(GameCheckError::Process(format!(
            "taskkill failed for process {pid}"
        )));
    }
    Ok(())
}

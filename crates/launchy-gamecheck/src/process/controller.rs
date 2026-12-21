use crate::Result;
use std::time::{Duration, Instant};

pub trait ProcessControl {
    fn is_running(&self, pid: u32) -> Result<bool>;
    fn terminate(&self, pid: u32) -> Result<()>;
    fn kill(&self, pid: u32) -> Result<()>;
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ProcessOutcome {
    pub was_running: bool,
    pub forced: bool,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct SystemProcessControl;

impl ProcessControl for SystemProcessControl {
    fn is_running(&self, pid: u32) -> Result<bool> {
        platform_is_running(pid)
    }

    fn terminate(&self, pid: u32) -> Result<()> {
        platform_terminate(pid)
    }

    fn kill(&self, pid: u32) -> Result<()> {
        platform_kill(pid)
    }
}

pub fn terminate_cleanly<C: ProcessControl + ?Sized>(
    control: &C,
    pid: u32,
    grace_period: Duration,
    poll_interval: Duration,
) -> Result<ProcessOutcome> {
    if !control.is_running(pid)? {
        return Ok(ProcessOutcome {
            was_running: false,
            forced: false,
        });
    }
    control.terminate(pid)?;
    let deadline = Instant::now() + grace_period;
    while Instant::now() < deadline {
        if !control.is_running(pid)? {
            return Ok(ProcessOutcome {
                was_running: true,
                forced: false,
            });
        }
        std::thread::sleep(poll_interval.min(Duration::from_millis(50)));
    }
    if control.is_running(pid)? {
        control.kill(pid)?;
    }
    Ok(ProcessOutcome {
        was_running: true,
        forced: true,
    })
}

#[cfg(unix)]
fn platform_is_running(pid: u32) -> Result<bool> {
    super::unix::is_running(pid)
}

#[cfg(windows)]
fn platform_is_running(pid: u32) -> Result<bool> {
    super::windows::is_running(pid)
}

#[cfg(unix)]
fn platform_terminate(pid: u32) -> Result<()> {
    super::unix::terminate(pid)
}

#[cfg(windows)]
fn platform_terminate(pid: u32) -> Result<()> {
    super::windows::terminate(pid)
}

#[cfg(unix)]
fn platform_kill(pid: u32) -> Result<()> {
    super::unix::kill(pid)
}

#[cfg(windows)]
fn platform_kill(pid: u32) -> Result<()> {
    super::windows::kill(pid)
}

#[cfg(not(any(unix, windows)))]
fn platform_is_running(_pid: u32) -> Result<bool> {
    Err(crate::GameCheckError::Process(
        "GameCheck is unsupported on this platform".to_owned(),
    ))
}

#[cfg(not(any(unix, windows)))]
fn platform_terminate(_pid: u32) -> Result<()> {
    Err(crate::GameCheckError::Process(
        "GameCheck is unsupported on this platform".to_owned(),
    ))
}

#[cfg(not(any(unix, windows)))]
fn platform_kill(_pid: u32) -> Result<()> {
    Err(crate::GameCheckError::Process(
        "GameCheck is unsupported on this platform".to_owned(),
    ))
}

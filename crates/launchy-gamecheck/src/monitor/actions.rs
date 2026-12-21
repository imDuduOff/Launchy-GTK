use crate::error::Result;
use std::process::Child;
use std::thread;
use std::time::{Duration, Instant};

#[cfg(unix)]
pub fn request_terminate(child: &Child) -> Result<()> {
    let result = unsafe { libc::kill(child.id() as i32, libc::SIGTERM) };
    if result == 0 {
        Ok(())
    } else {
        Err(std::io::Error::last_os_error().into())
    }
}

#[cfg(not(unix))]
pub fn request_terminate(child: &mut Child) -> Result<()> {
    child.kill()?;
    Ok(())
}

pub fn stop_child(child: &mut Child, grace: Duration) -> Result<()> {
    if child.try_wait()?.is_some() {
        return Ok(());
    }
    request_terminate(child)?;
    let started = Instant::now();
    loop {
        if child.try_wait()?.is_some() {
            return Ok(());
        }
        if started.elapsed() >= grace {
            break;
        }
        thread::sleep(Duration::from_millis(25));
    }
    child.kill()?;
    child.wait()?;
    Ok(())
}

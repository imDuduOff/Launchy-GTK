mod controller;
#[cfg(unix)]
mod unix;
#[cfg(windows)]
mod windows;

pub use controller::{terminate_cleanly, ProcessControl, ProcessOutcome, SystemProcessControl};

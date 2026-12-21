pub mod config;
pub mod error;
pub mod events;
pub mod monitor;
pub mod platform;
pub mod report;
pub mod sampler;

pub use config::GameCheckConfig;
pub use error::{GameCheckError, Result};
pub use events::{Action, HealthSample, MonitorEvent, Severity};
pub use monitor::{launch_and_monitor, GameMonitor};

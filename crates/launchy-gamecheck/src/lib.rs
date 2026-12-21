pub mod config;
pub mod diagnostic;
pub mod monitor;
pub mod process;
pub mod report;

use thiserror::Error;

#[derive(Debug, Error)]
pub enum GameCheckError {
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),
    #[error("configuration error: {0}")]
    Config(String),
    #[error("process error: {0}")]
    Process(String),
}

pub use config::MonitorConfig;
pub use diagnostic::{DiagnosticEvent, DiagnosticRules, Severity};
pub use monitor::{Monitor, SessionState};

pub type Result<T> = std::result::Result<T, GameCheckError>;

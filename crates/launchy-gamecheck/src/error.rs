use thiserror::Error;

#[derive(Debug, Error)]
pub enum GameCheckError {
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),
    #[error("invalid configuration: {0}")]
    InvalidConfig(String),
    #[error("process error: {0}")]
    Process(String),
    #[error("unsupported platform: {0}")]
    Unsupported(String),
}

pub type Result<T> = std::result::Result<T, GameCheckError>;

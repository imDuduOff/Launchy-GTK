use thiserror::Error;

#[derive(Debug, Error)]
pub enum LaunchyError {
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),
    #[error("invalid input: {0}")]
    InvalidInput(String),
    #[error("game not found: {0}")]
    GameNotFound(String),
    #[error("download failed: {0}")]
    Download(String),
    #[error("process error: {0}")]
    Process(String),
    #[error("state error: {0}")]
    State(String),
}

pub type Result<T> = std::result::Result<T, LaunchyError>;

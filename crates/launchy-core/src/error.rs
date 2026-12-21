use thiserror::Error;

#[derive(Debug, Error)]
pub enum LaunchyError {
    #[error("configuration error: {0}")]
    Config(String),
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),
    #[error("TOML decoding error: {0}")]
    TomlDecode(#[from] toml::de::Error),
    #[error("TOML encoding error: {0}")]
    TomlEncode(#[from] toml::ser::Error),
    #[error("invalid game: {0}")]
    InvalidGame(String),
    #[error("download error: {0}")]
    Download(String),
    #[error("checksum mismatch: expected {expected}, received {actual}")]
    Checksum { expected: String, actual: String },
}

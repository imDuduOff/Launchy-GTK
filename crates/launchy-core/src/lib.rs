pub mod config;
pub mod download;
pub mod error;
pub mod game;
pub mod paths;

pub use config::{AppConfig, ConfigStore, GameCheckConfig, DEFAULT_DOWNLOAD_BASE_URL};
pub use error::LaunchyError;
pub use game::{Catalog, Game, GameKind, LaunchRequest};
pub use paths::AppPaths;

pub type Result<T> = std::result::Result<T, LaunchyError>;

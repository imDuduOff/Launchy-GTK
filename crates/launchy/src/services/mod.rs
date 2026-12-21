pub mod downloads;
pub mod gamecheck;
pub mod games;
pub mod wallpaper;

pub use downloads::{DownloadService, DownloadedGame};
pub use games::{launch, RunningGame};

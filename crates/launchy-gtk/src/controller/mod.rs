pub mod download;
pub mod launch;
pub mod library;
pub mod onboarding;
pub mod ui;

pub use download::DownloadController;
pub use launch::LaunchController;
pub use library::LibraryController;
pub use onboarding::OnboardingController;

use launchy_core::Result;

#[derive(Clone)]
pub struct AppServices {
    pub library: LibraryController,
    pub launch: LaunchController,
    pub download: DownloadController,
    pub onboarding: OnboardingController,
}

impl AppServices {
    pub fn new() -> Result<Self> {
        Ok(Self {
            library: LibraryController::new()?,
            launch: LaunchController::default(),
            download: DownloadController::new()?,
            onboarding: OnboardingController::new()?,
        })
    }
}

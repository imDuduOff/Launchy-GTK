use launchy_core::model::{Settings, Wallpaper};
use launchy_core::repository::{JsonSettingsRepository, LaunchyPaths};
use launchy_core::service::SettingsService;
use launchy_core::Result;
use std::sync::Arc;

#[derive(Clone)]
pub struct OnboardingController {
    settings: SettingsService,
}

impl OnboardingController {
    pub fn new() -> Result<Self> {
        let paths = LaunchyPaths::new()?;
        paths.ensure()?;
        Ok(Self {
            settings: SettingsService::new(Arc::new(JsonSettingsRepository::new(
                paths.settings_file(),
            ))),
        })
    }

    pub fn settings(&self) -> Result<Settings> {
        self.settings.get()
    }

    pub fn select_wallpaper(&self, wallpaper: Wallpaper) -> Result<Settings> {
        let mut settings = self.settings.get()?;
        settings.wallpaper = wallpaper;
        settings.onboarded = true;
        self.settings.update(&settings)
    }
}

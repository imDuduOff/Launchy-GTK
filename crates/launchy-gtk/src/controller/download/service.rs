use launchy_core::model::{DownloadItem, DownloadRequest};
use launchy_core::repository::{JsonSettingsRepository, LaunchyPaths};
use launchy_core::service::{DownloadService, SettingsService};
use launchy_core::Result;
use std::sync::Arc;

#[derive(Clone)]
pub struct DownloadController {
    service: DownloadService,
    settings: SettingsService,
    fallback_directory: String,
}

impl DownloadController {
    pub fn new() -> Result<Self> {
        let paths = LaunchyPaths::new()?;
        paths.ensure()?;
        let settings =
            SettingsService::new(Arc::new(JsonSettingsRepository::new(paths.settings_file())));
        let fallback_directory = paths.download_dir().to_string_lossy().into_owned();
        Ok(Self {
            service: DownloadService::default(),
            settings,
            fallback_directory,
        })
    }

    pub fn download(&self, request: &DownloadRequest) -> Result<DownloadItem> {
        self.service.download(request)
    }

    pub fn default_destination(&self) -> String {
        self.settings
            .get()
            .map(|settings| settings.download_dir)
            .unwrap_or_else(|_| self.fallback_directory.clone())
    }
}

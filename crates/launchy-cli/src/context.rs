use launchy_core::model::DownloadRequest;
use launchy_core::repository::{JsonGameRepository, JsonSettingsRepository, LaunchyPaths};
use launchy_core::service::{DownloadService, LibraryService, SettingsService};
use launchy_core::Result;
use std::sync::Arc;

pub struct Context {
    pub paths: LaunchyPaths,
    pub library: LibraryService,
    pub settings: SettingsService,
    pub downloads: DownloadService,
}

impl Context {
    pub fn new() -> Result<Self> {
        let paths = LaunchyPaths::new()?;
        paths.ensure()?;
        let library = LibraryService::new(Arc::new(JsonGameRepository::new(paths.library_file())));
        let settings =
            SettingsService::new(Arc::new(JsonSettingsRepository::new(paths.settings_file())));
        let downloads = DownloadService::default();
        Ok(Self {
            paths,
            library,
            settings,
            downloads,
        })
    }

    pub fn download_request(
        &self,
        remote_id: String,
        title: String,
        file_name: String,
        destination: Option<String>,
    ) -> Result<DownloadRequest> {
        let destination = destination
            .or_else(|| {
                self.settings
                    .get()
                    .ok()
                    .map(|settings| settings.download_dir)
            })
            .unwrap_or_else(|| self.paths.download_dir().to_string_lossy().into_owned());
        Ok(DownloadRequest::new(
            remote_id,
            title,
            file_name,
            destination,
        ))
    }
}

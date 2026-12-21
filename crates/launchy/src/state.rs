use launchy_core::{AppConfig, AppPaths, Catalog, ConfigStore, Result};
use std::path::PathBuf;

pub struct AppState {
    pub paths: AppPaths,
    pub config: AppConfig,
    pub catalog: Catalog,
    pub config_store: ConfigStore,
}

impl AppState {
    pub fn load() -> Result<Self> {
        let paths = AppPaths::discover();
        paths.ensure()?;
        let config_store = ConfigStore::new(paths.config_path());
        let first_run = !config_store.exists();
        let mut config = config_store.load()?;
        if first_run {
            config.library_dir = paths.data_dir.join("Games");
            config.downloads_dir = paths.downloads_dir();
        }
        let catalog = Catalog::load(paths.catalog_path())?;
        Ok(Self {
            paths,
            config,
            catalog,
            config_store,
        })
    }

    pub fn save(&self) -> Result<()> {
        self.config_store.save(&self.config)?;
        self.catalog.save(self.paths.catalog_path())
    }

    pub fn add_executable(&mut self, path: PathBuf) -> Result<String> {
        let title = path
            .file_stem()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_else(|| "Jeu local".to_owned());
        let id = format!(
            "local-{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|duration| duration.as_millis())
                .unwrap_or_default()
        );
        let game = launchy_core::Game::executable(id.clone(), title, path);
        self.catalog.add(game)?;
        self.save()?;
        Ok(id)
    }
}

use crate::model::Settings;
use crate::repository::SettingsRepository;
use crate::Result;
use std::sync::Arc;

#[derive(Clone)]
pub struct SettingsService {
    repository: Arc<dyn SettingsRepository>,
}

impl SettingsService {
    pub fn new(repository: Arc<dyn SettingsRepository>) -> Self {
        Self { repository }
    }

    pub fn get(&self) -> Result<Settings> {
        self.repository.load()
    }

    pub fn update(&self, settings: &Settings) -> Result<Settings> {
        settings.validate()?;
        self.repository.save(settings)?;
        Ok(settings.clone())
    }
}

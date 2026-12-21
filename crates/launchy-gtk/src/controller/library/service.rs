use launchy_core::model::{DownloadRequest, Game};
use launchy_core::repository::{JsonGameRepository, LaunchyPaths};
use launchy_core::service::LibraryService;
use launchy_core::Result;
use std::path::Path;
use std::sync::Arc;
use uuid::Uuid;

#[derive(Clone)]
pub struct LibraryController {
    service: LibraryService,
}

impl LibraryController {
    pub fn new() -> Result<Self> {
        let paths = LaunchyPaths::new()?;
        paths.ensure()?;
        let repository = Arc::new(JsonGameRepository::new(paths.library_file()));
        Ok(Self {
            service: LibraryService::new(repository),
        })
    }

    pub fn list(&self) -> Result<Vec<Game>> {
        self.service.list()
    }

    pub fn get(&self, id: Uuid) -> Result<Game> {
        self.service.get(id)
    }

    pub fn add_local(&self, title: String, executable: String) -> Result<Game> {
        self.service.add_local(title, executable)
    }

    pub fn add_remote(&self, title: String, remote_id: String) -> Result<Game> {
        self.service.add_remote(title, remote_id)
    }

    pub fn add_downloaded(&self, request: &DownloadRequest) -> Result<Game> {
        let mut game = self
            .service
            .add_remote(request.title.clone(), request.remote_id.clone())?;
        let executable = Path::new(&request.destination_dir).join(&request.file_name);
        game.executable = Some(executable.to_string_lossy().into_owned());
        game.install_dir = Some(request.destination_dir.clone());
        game.mark_stopped();
        self.service.save(&game)?;
        Ok(game)
    }

    pub fn save(&self, game: &Game) -> Result<()> {
        self.service.save(game)
    }

    pub fn remove(&self, id: Uuid) -> Result<()> {
        self.service.remove(id)
    }
}

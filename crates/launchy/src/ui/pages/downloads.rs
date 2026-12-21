use crate::services::DownloadService;
use crate::state::AppState;
use crate::ui::widgets::section_header;
use gtk4::prelude::*;
use gtk4::{glib, Box, Button, Entry, Label, Orientation, ProgressBar};
use launchy_core::Game;
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::mpsc::TryRecvError;
use std::time::Duration;

pub struct DownloadsPage {
    pub root: Box,
    entry: Entry,
    button: Button,
    progress: ProgressBar,
    status: Label,
    state: Rc<RefCell<AppState>>,
}

impl DownloadsPage {
    pub fn new(state: Rc<RefCell<AppState>>) -> Self {
        let root = Box::new(Orientation::Vertical, 12);
        root.set_margin_top(18);
        root.set_margin_bottom(18);
        root.set_margin_start(18);
        root.set_margin_end(18);
        root.append(&section_header(
            "Télécharger un jeu",
            "Le manifeste et le paquet sont vérifiés avant d’être ajoutés à la bibliothèque.",
        ));
        let form = Box::new(Orientation::Horizontal, 8);
        let entry = Entry::new();
        entry.set_placeholder_text(Some("Identifiant du jeu"));
        entry.set_hexpand(true);
        let button = Button::with_label("Télécharger");
        button.add_css_class("suggested-action");
        form.append(&entry);
        form.append(&button);
        root.append(&form);
        let progress = ProgressBar::new();
        progress.set_show_text(true);
        progress.set_fraction(0.0);
        root.append(&progress);
        let status = Label::new(Some("Entrez l’identifiant fourni par le service Launchy."));
        status.set_halign(gtk4::Align::Start);
        status.set_wrap(true);
        status.add_css_class("dim-label");
        root.append(&status);
        let page = Self {
            root,
            entry,
            button,
            progress,
            status,
            state,
        };
        page.connect();
        page
    }

    fn connect(&self) {
        let entry = self.entry.clone();
        let button = self.button.clone();
        let progress = self.progress.clone();
        let status = self.status.clone();
        let state = self.state.clone();
        self.button.connect_clicked(move |_| {
            let id = entry.text().trim().to_owned();
            if id.is_empty() {
                status.set_text("L’identifiant ne peut pas être vide.");
                return;
            }
            entry.set_sensitive(false);
            button.set_sensitive(false);
            progress.set_fraction(0.15);
            status.set_text("Lecture du manifeste…");
            let (sender, receiver) = std::sync::mpsc::channel();
            let base_url = state.borrow().config.download_base_url.clone();
            let directory = state.borrow().config.downloads_dir.clone();
            std::thread::spawn(move || {
                let result = DownloadService::new(base_url).download(&id, &directory);
                let _ = sender.send(result);
            });
            let entry = entry.clone();
            let button = button.clone();
            let progress = progress.clone();
            let status = status.clone();
            let state = state.clone();
            glib::timeout_add_local(Duration::from_millis(100), move || {
                match receiver.try_recv() {
                    Ok(Ok(downloaded)) => {
                        let game = Game::download(
                            downloaded.manifest.id.clone(),
                            downloaded.manifest.title.clone(),
                            downloaded.manifest.id.clone(),
                        );
                        let result = {
                            let mut state = state.borrow_mut();
                            state.catalog.add(game).and_then(|_| state.save())
                        };
                        match result {
                            Ok(()) => {
                                progress.set_fraction(1.0);
                                status.set_text(&format!(
                                    "{} est prêt dans la bibliothèque.",
                                    downloaded.manifest.title
                                ));
                            }
                            Err(error) => {
                                status.set_text(&format!("Sauvegarde impossible: {error}"))
                            }
                        }
                        entry.set_sensitive(true);
                        button.set_sensitive(true);
                        glib::ControlFlow::Break
                    }
                    Ok(Err(error)) => {
                        progress.set_fraction(0.0);
                        status.set_text(&format!("Téléchargement impossible: {error}"));
                        entry.set_sensitive(true);
                        button.set_sensitive(true);
                        glib::ControlFlow::Break
                    }
                    Err(TryRecvError::Empty) => glib::ControlFlow::Continue,
                    Err(TryRecvError::Disconnected) => {
                        status.set_text("Le téléchargement a été interrompu.");
                        entry.set_sensitive(true);
                        button.set_sensitive(true);
                        glib::ControlFlow::Break
                    }
                }
            });
        });
        self.entry.connect_activate({
            let button = self.button.clone();
            move |_| button.emit_clicked()
        });
    }
}

use crate::services::wallpaper;
use crate::state::AppState;
use crate::ui::widgets::{choose_file, choose_folder, section_header, window_for};
use gtk4::prelude::*;
use gtk4::{Align, Box, Button, Label, Orientation, Switch};
use std::cell::RefCell;
use std::rc::Rc;

pub struct SettingsPage {
    pub root: Box,
    state: Rc<RefCell<AppState>>,
    library_label: Label,
    downloads_label: Label,
    wallpaper_label: Label,
    gamecheck: Switch,
    status: Label,
}

impl SettingsPage {
    pub fn new(state: Rc<RefCell<AppState>>) -> Self {
        let root = Box::new(Orientation::Vertical, 12);
        root.set_margin_top(18);
        root.set_margin_bottom(18);
        root.set_margin_start(18);
        root.set_margin_end(18);
        root.append(&section_header(
            "Réglages",
            "Les modifications sont enregistrées sur cet ordinateur.",
        ));
        let library_button = Button::with_label("Dossier de la bibliothèque");
        let library_label = Label::new(None);
        let downloads_button = Button::with_label("Dossier des téléchargements");
        let downloads_label = Label::new(None);
        let wallpaper_button = Button::with_label("Wallpaper");
        let wallpaper_label = Label::new(None);
        let gamecheck = Switch::new();
        gamecheck.set_active(state.borrow().config.gamecheck.enabled);
        let gamecheck_row = Box::new(Orientation::Horizontal, 8);
        let gamecheck_label = Label::new(Some("Activer Launchy GameCheck"));
        gamecheck_label.set_halign(Align::Start);
        gamecheck_label.set_hexpand(true);
        gamecheck_row.append(&gamecheck_label);
        gamecheck_row.append(&gamecheck);
        let save = Button::with_label("Enregistrer");
        save.add_css_class("suggested-action");
        let status = Label::new(None);
        status.add_css_class("dim-label");
        root.append(&library_button);
        root.append(&library_label);
        root.append(&downloads_button);
        root.append(&downloads_label);
        root.append(&wallpaper_button);
        root.append(&wallpaper_label);
        root.append(&gamecheck_row);
        root.append(&save);
        root.append(&status);
        let page = Self {
            root,
            state,
            library_label,
            downloads_label,
            wallpaper_label,
            gamecheck,
            status,
        };
        page.connect(library_button, downloads_button, wallpaper_button, save);
        page.refresh_labels();
        page
    }

    fn connect(
        &self,
        library_button: Button,
        downloads_button: Button,
        wallpaper_button: Button,
        save: Button,
    ) {
        let root = self.root.clone();
        let state = self.state.clone();
        let library_label = self.library_label.clone();
        library_button.connect_clicked(move |_| {
            let state = state.clone();
            let library_label = library_label.clone();
            if let Some(window) = window_for(&root) {
                choose_folder(&window, "Dossier de la bibliothèque", move |path| {
                    state.borrow_mut().config.library_dir = path.clone();
                    library_label.set_text(&path.display().to_string());
                });
            }
        });
        let root = self.root.clone();
        let state = self.state.clone();
        let downloads_label = self.downloads_label.clone();
        downloads_button.connect_clicked(move |_| {
            let state = state.clone();
            let downloads_label = downloads_label.clone();
            if let Some(window) = window_for(&root) {
                choose_folder(&window, "Dossier des téléchargements", move |path| {
                    state.borrow_mut().config.downloads_dir = path.clone();
                    downloads_label.set_text(&path.display().to_string());
                });
            }
        });
        let root = self.root.clone();
        let state = self.state.clone();
        let wallpaper_label = self.wallpaper_label.clone();
        wallpaper_button.connect_clicked(move |_| {
            let state = state.clone();
            let wallpaper_label = wallpaper_label.clone();
            if let Some(window) = window_for(&root) {
                choose_file(
                    &window,
                    "Wallpaper",
                    &["*.svg", "*.png", "*.jpg", "*.jpeg", "*.webp"],
                    move |path| match wallpaper::apply(&mut state.borrow_mut().config, path.clone())
                    {
                        Ok(()) => wallpaper_label.set_text(&path.display().to_string()),
                        Err(error) => wallpaper_label.set_text(&error.to_string()),
                    },
                );
            }
        });
        let state = self.state.clone();
        let gamecheck = self.gamecheck.clone();
        let status = self.status.clone();
        save.connect_clicked(move |_| {
            state.borrow_mut().config.gamecheck.enabled = gamecheck.is_active();
            match state.borrow().save() {
                Ok(()) => status.set_text("Réglages enregistrés."),
                Err(error) => status.set_text(&error.to_string()),
            }
        });
    }

    fn refresh_labels(&self) {
        let state = self.state.borrow();
        self.library_label
            .set_text(&state.config.library_dir.display().to_string());
        self.downloads_label
            .set_text(&state.config.downloads_dir.display().to_string());
        self.wallpaper_label.set_text(
            &state
                .config
                .wallpaper
                .as_ref()
                .map(|path| path.display().to_string())
                .unwrap_or_else(|| "Aucun wallpaper sélectionné".to_owned()),
        );
    }
}

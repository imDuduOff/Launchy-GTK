use crate::services::wallpaper;
use crate::state::AppState;
use crate::ui::icons;
use crate::ui::widgets::{choose_file, choose_folder, window_for};
use gtk4::prelude::*;
use gtk4::{Align, Box, Button, Label, Orientation};
use std::cell::RefCell;
use std::rc::Rc;

pub struct OnboardingPage {
    pub root: Box,
    state: Rc<RefCell<AppState>>,
    on_finished: Rc<dyn Fn()>,
    library_label: Label,
    wallpaper_label: Label,
}

impl OnboardingPage {
    pub fn new(state: Rc<RefCell<AppState>>, on_finished: Rc<dyn Fn()>) -> Self {
        let root = Box::new(Orientation::Vertical, 16);
        root.set_halign(Align::Center);
        root.set_valign(Align::Center);
        root.set_margin_top(32);
        root.set_margin_bottom(32);
        root.set_margin_start(32);
        root.set_margin_end(32);
        root.add_css_class("onboarding");
        let logo = icons::image(icons::LAUNCHY);
        logo.set_pixel_size(64);
        root.append(&logo);
        let title = Label::new(Some("Bienvenue dans Launchy"));
        title.add_css_class("title-1");
        root.append(&title);
        let subtitle = Label::new(Some(
            "Préparez votre bibliothèque et choisissez une ambiance avant de lancer vos jeux.",
        ));
        subtitle.set_wrap(true);
        subtitle.add_css_class("dim-label");
        root.append(&subtitle);
        let library_button = Button::with_label("Choisir le dossier de jeux");
        let library_label = Label::new(None);
        library_label.set_wrap(true);
        library_label.add_css_class("dim-label");
        root.append(&library_button);
        root.append(&library_label);
        let wallpaper_button = Button::with_label("Choisir un wallpaper");
        let wallpaper_label = Label::new(Some("SVG, PNG, JPEG ou WebP depuis votre ordinateur."));
        wallpaper_label.set_wrap(true);
        wallpaper_label.add_css_class("dim-label");
        root.append(&wallpaper_button);
        root.append(&wallpaper_label);
        let finish = Button::with_label("Commencer");
        finish.add_css_class("suggested-action");
        finish.set_halign(Align::Center);
        root.append(&finish);
        let page = Self {
            root,
            state,
            on_finished,
            library_label,
            wallpaper_label,
        };
        page.connect(library_button, wallpaper_button, finish);
        page.refresh_labels();
        page
    }

    fn connect(&self, library_button: Button, wallpaper_button: Button, finish: Button) {
        let root = self.root.clone();
        let state = self.state.clone();
        let library_label = self.library_label.clone();
        library_button.connect_clicked(move |_| {
            let state = state.clone();
            let library_label = library_label.clone();
            if let Some(window) = window_for(&root) {
                choose_folder(&window, "Dossier de jeux", move |path| {
                    state.borrow_mut().config.library_dir = path.clone();
                    library_label.set_text(&path.display().to_string());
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
                    "Wallpaper de Launchy",
                    &["*.svg", "*.png", "*.jpg", "*.jpeg", "*.webp"],
                    move |path| {
                        let result = wallpaper::apply(&mut state.borrow_mut().config, path.clone());
                        match result {
                            Ok(()) => wallpaper_label.set_text(&path.display().to_string()),
                            Err(error) => wallpaper_label.set_text(&error.to_string()),
                        }
                    },
                );
            }
        });
        let state = self.state.clone();
        let on_finished = self.on_finished.clone();
        finish.connect_clicked(move |_| {
            if let Err(error) = state.borrow().save() {
                eprintln!("impossible de sauvegarder la configuration: {error}");
                return;
            }
            on_finished();
        });
    }

    fn refresh_labels(&self) {
        let state = self.state.borrow();
        self.library_label
            .set_text(&state.config.library_dir.display().to_string());
        if let Some(path) = &state.config.wallpaper {
            self.wallpaper_label.set_text(&path.display().to_string());
        }
    }
}

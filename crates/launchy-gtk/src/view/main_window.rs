use super::{GameRow, StatusBar, WallpaperPicker};
use crate::assets;
use crate::controller::ui::{download_actions, library_actions, onboarding_actions};
use crate::controller::AppServices;
use gtk::prelude::*;
use launchy_core::model::Wallpaper;
use std::thread;

#[derive(Clone)]
pub struct MainWindow {
    pub window: gtk::ApplicationWindow,
    pub stack: gtk::Stack,
    pub games_box: gtk::Box,
    pub stats_label: gtk::Label,
    pub status: StatusBar,
    pub wallpaper_picker: WallpaperPicker,
    pub title_entry: gtk::Entry,
    pub executable_entry: gtk::Entry,
    pub remote_id_entry: gtk::Entry,
    pub remote_title_entry: gtk::Entry,
    pub file_name_entry: gtk::Entry,
    pub destination_entry: gtk::Entry,
    pub continue_button: gtk::Button,
    pub add_button: gtk::Button,
    pub download_button: gtk::Button,
    pub refresh_button: gtk::Button,
    pub add_confirm_button: gtk::Button,
    pub download_confirm_button: gtk::Button,
}

impl MainWindow {
    pub fn new(application: &gtk::Application) -> Self {
        let window = gtk::ApplicationWindow::builder()
            .application(application)
            .title("Launchy")
            .default_width(1100)
            .default_height(720)
            .build();
        window.add_css_class("launchy-window");
        let root = gtk::Box::new(gtk::Orientation::Vertical, 0);
        let header = gtk::HeaderBar::new();
        let title = gtk::Label::new(Some("Launchy"));
        title.add_css_class("application-title");
        header.set_title_widget(Some(&title));
        let add_button = gtk::Button::with_label("Ajouter un jeu");
        add_button.add_css_class("suggested-action");
        let download_button = gtk::Button::with_label("Télécharger");
        let refresh_button = gtk::Button::with_label("Actualiser");
        header.pack_start(&add_button);
        header.pack_start(&download_button);
        header.pack_end(&refresh_button);
        root.append(&header);
        let stack = gtk::Stack::new();
        stack.set_vexpand(true);
        root.append(&stack);
        window.set_child(Some(&root));
        let wallpaper_picker = WallpaperPicker::new(Wallpaper::Aurora);
        let logo = gtk::Picture::for_filename(assets::logo_path());
        logo.set_size_request(96, 96);
        let welcome = gtk::Label::new(Some("Bienvenue sur Launchy"));
        welcome.add_css_class("onboarding-title");
        let subtitle = gtk::Label::new(Some("Votre bibliothèque de jeux, simplement."));
        subtitle.add_css_class("onboarding-subtitle");
        let continue_button = gtk::Button::with_label("Commencer");
        continue_button.add_css_class("suggested-action");
        let onboarding = gtk::Box::new(gtk::Orientation::Vertical, 18);
        onboarding.add_css_class("onboarding-page");
        onboarding.set_margin_top(48);
        onboarding.set_margin_bottom(48);
        onboarding.set_margin_start(48);
        onboarding.set_margin_end(48);
        onboarding.append(&logo);
        onboarding.append(&welcome);
        onboarding.append(&subtitle);
        onboarding.append(&wallpaper_picker.widget);
        onboarding.append(&continue_button);
        stack.add_named(&onboarding, Some("onboarding"));
        let stats_label = gtk::Label::new(Some("Votre bibliothèque"));
        stats_label.set_xalign(0.0);
        stats_label.add_css_class("section-title");
        let games_box = gtk::Box::new(gtk::Orientation::Vertical, 4);
        games_box.add_css_class("games-list");
        let scrolled = gtk::ScrolledWindow::new();
        scrolled.set_vexpand(true);
        scrolled.set_child(Some(&games_box));
        let title_entry = gtk::Entry::new();
        title_entry.set_placeholder_text(Some("Titre du jeu"));
        let executable_entry = gtk::Entry::new();
        executable_entry.set_placeholder_text(Some("Chemin de l’exécutable"));
        let add_confirm_button = gtk::Button::with_label("Ajouter l’exécutable");
        add_confirm_button.add_css_class("suggested-action");
        let add_form = gtk::Box::new(gtk::Orientation::Vertical, 8);
        add_form.append(&title_entry);
        add_form.append(&executable_entry);
        add_form.append(&add_confirm_button);
        let add_expander = gtk::Expander::new(Some("Ajouter un exécutable local"));
        add_expander.set_child(Some(&add_form));
        let remote_id_entry = gtk::Entry::new();
        remote_id_entry.set_placeholder_text(Some("Identifiant du jeu"));
        let remote_title_entry = gtk::Entry::new();
        remote_title_entry.set_placeholder_text(Some("Titre du jeu"));
        let file_name_entry = gtk::Entry::new();
        file_name_entry.set_placeholder_text(Some("Nom du fichier téléchargé"));
        let destination_entry = gtk::Entry::new();
        destination_entry.set_placeholder_text(Some("Dossier de destination"));
        let download_confirm_button = gtk::Button::with_label("Télécharger le jeu");
        download_confirm_button.add_css_class("suggested-action");
        let download_form = gtk::Box::new(gtk::Orientation::Vertical, 8);
        download_form.append(&remote_id_entry);
        download_form.append(&remote_title_entry);
        download_form.append(&file_name_entry);
        download_form.append(&destination_entry);
        download_form.append(&download_confirm_button);
        let download_expander = gtk::Expander::new(Some("Télécharger depuis le catalogue"));
        download_expander.set_child(Some(&download_form));
        let status = StatusBar::new();
        let library = gtk::Box::new(gtk::Orientation::Vertical, 12);
        library.add_css_class("library-page");
        library.set_margin_top(20);
        library.set_margin_bottom(20);
        library.set_margin_start(20);
        library.set_margin_end(20);
        library.append(&stats_label);
        library.append(&scrolled);
        library.append(&add_expander);
        library.append(&download_expander);
        library.append(&status.widget);
        stack.add_named(&library, Some("library"));
        stack.set_visible_child_name("onboarding");
        Self {
            window,
            stack,
            games_box,
            stats_label,
            status,
            wallpaper_picker,
            title_entry,
            executable_entry,
            remote_id_entry,
            remote_title_entry,
            file_name_entry,
            destination_entry,
            continue_button,
            add_button,
            download_button,
            refresh_button,
            add_confirm_button,
            download_confirm_button,
        }
    }

    pub fn connect(&self, services: AppServices) {
        library_actions::connect(self, services.clone());
        download_actions::connect(self, services.clone());
        onboarding_actions::connect(self, services.clone());
        if let Ok(settings) = services.onboarding.settings() {
            self.wallpaper_picker.select(settings.wallpaper);
        }
        let onboarded = services
            .onboarding
            .settings()
            .map(|settings| settings.onboarded)
            .unwrap_or(false);
        if onboarded {
            self.show_library();
        }
        self.refresh(&services);
    }

    pub fn show_library(&self) {
        self.stack.set_visible_child_name("library");
    }

    pub fn show_onboarding(&self) {
        self.stack.set_visible_child_name("onboarding");
    }

    pub fn refresh(&self, services: &AppServices) {
        while let Some(child) = self.games_box.first_child() {
            self.games_box.remove(&child);
        }
        match services.library.list() {
            Ok(games) => {
                self.stats_label
                    .set_text(&format!("Votre bibliothèque · {} jeu(x)", games.len()));
                for game in games {
                    let row = GameRow::new(game.clone());
                    let launch_window = self.clone();
                    let launch_services = services.clone();
                    let launch_game = game.clone();
                    row.launch_button.connect_clicked(move |_| {
                        let mut game = launch_game.clone();
                        match launch_services.launch.launch(&game) {
                            Ok(mut child) => {
                                game.mark_running();
                                if let Err(error) = launch_services.library.save(&game) {
                                    launch_window.status.set_error(&error.to_string());
                                    return;
                                }
                                launch_window.status.set_message(&format!(
                                    "{} lancé (pid {})",
                                    game.title,
                                    child.id()
                                ));
                                let library = launch_services.library.clone();
                                let mut tracked = game.clone();
                                thread::spawn(move || {
                                    let _ = child.wait();
                                    tracked.mark_stopped();
                                    let _ = library.save(&tracked);
                                });
                            }
                            Err(error) => launch_window.status.set_error(&error.to_string()),
                        }
                    });
                    let remove_window = self.clone();
                    let remove_services = services.clone();
                    let remove_game = game.clone();
                    row.remove_button.connect_clicked(move |_| {
                        match remove_services.library.remove(remove_game.id) {
                            Ok(()) => {
                                remove_window
                                    .status
                                    .set_message(&format!("{} retiré", remove_game.title));
                                remove_window.refresh(&remove_services);
                            }
                            Err(error) => remove_window.status.set_error(&error.to_string()),
                        }
                    });
                    self.games_box.append(&row.widget);
                }
            }
            Err(error) => self.status.set_error(&error.to_string()),
        }
    }
}

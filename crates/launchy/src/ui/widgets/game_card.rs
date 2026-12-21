use super::super::icons;
use gtk4::prelude::*;
use gtk4::{Align, Box, Button, Label, Orientation};
use launchy_core::Game;

pub struct GameCard {
    pub root: Box,
    pub launch: Button,
    pub favorite: Button,
}

impl GameCard {
    pub fn new(game: &Game) -> Self {
        let root = Box::new(Orientation::Vertical, 12);
        root.add_css_class("card");
        root.set_margin_top(12);
        root.set_margin_bottom(12);
        root.set_margin_start(12);
        root.set_margin_end(12);
        let heading = Box::new(Orientation::Horizontal, 8);
        heading.append(&icons::image(icons::CONTROLLER));
        let title = Label::new(Some(&game.title));
        title.set_halign(Align::Start);
        title.add_css_class("heading");
        title.set_hexpand(true);
        heading.append(&title);
        let favorite = Button::with_label(if game.favorite {
            "Retirer des favoris"
        } else {
            "Favori"
        });
        favorite.add_css_class("flat");
        let launch = Button::with_label("Lancer");
        launch.add_css_class("suggested-action");
        launch.set_sensitive(game.installed && game.executable.is_some());
        let status = Label::new(Some(if game.installed {
            "Prêt"
        } else {
            "Paquet téléchargé"
        }));
        status.add_css_class("dim-label");
        root.append(&heading);
        root.append(&status);
        let actions = Box::new(Orientation::Horizontal, 8);
        actions.append(&favorite);
        actions.append(&launch);
        root.append(&actions);
        Self {
            root,
            launch,
            favorite,
        }
    }
}

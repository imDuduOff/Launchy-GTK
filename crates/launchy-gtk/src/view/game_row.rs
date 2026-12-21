use gtk::prelude::*;
use launchy_core::model::Game;

pub struct GameRow {
    pub widget: gtk::Box,
    pub game: Game,
    pub launch_button: gtk::Button,
    pub remove_button: gtk::Button,
}

impl GameRow {
    pub fn new(game: Game) -> Self {
        let widget = gtk::Box::new(gtk::Orientation::Horizontal, 12);
        widget.add_css_class("game-card");
        widget.set_margin_top(8);
        widget.set_margin_bottom(8);
        widget.set_margin_start(12);
        widget.set_margin_end(12);
        let title = gtk::Label::new(Some(&game.title));
        title.set_xalign(0.0);
        title.set_hexpand(true);
        title.add_css_class("game-title");
        let status = gtk::Label::new(Some(&format!("{:?}", game.status)));
        status.add_css_class("game-status");
        let launch_button = gtk::Button::with_label("Lancer");
        launch_button.add_css_class("suggested-action");
        let remove_button = gtk::Button::with_label("Retirer");
        remove_button.add_css_class("destructive-action");
        widget.append(&title);
        widget.append(&status);
        widget.append(&launch_button);
        widget.append(&remove_button);
        Self {
            widget,
            game,
            launch_button,
            remove_button,
        }
    }
}

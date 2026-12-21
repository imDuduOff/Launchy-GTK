use crate::state::AppState;
use crate::ui::{main_window, theme};
use gtk4::prelude::*;
use gtk4::{gio, glib};
use libadwaita as adw;
use std::cell::RefCell;
use std::rc::Rc;

pub fn run() -> glib::ExitCode {
    let app = adw::Application::new(Some("fr.launchy.Launchy"), Default::default());
    app.set_accels_for_action("app.quit", &["<Ctrl>q"]);
    let quit = gio::SimpleAction::new("quit", None);
    quit.connect_activate({
        let app = app.clone();
        move |_, _| app.quit()
    });
    app.add_action(&quit);
    app.connect_startup(|_| {
        if let Err(error) = theme::load() {
            eprintln!("impossible de charger le thème: {error}");
        }
    });
    app.connect_activate(|app| {
        let state = AppState::load().unwrap_or_else(|error| {
            eprintln!("impossible de charger Launchy: {error}");
            std::process::exit(1);
        });
        let window = main_window::build(app, Rc::new(RefCell::new(state)));
        window.present();
    });
    app.run()
}

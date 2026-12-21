use crate::controller::AppServices;
use crate::style;
use crate::view::MainWindow;
use gtk::prelude::*;

pub fn run() {
    let application = gtk::Application::builder()
        .application_id("fr.launchy.Launchy")
        .build();
    style::loader::load();
    application.connect_activate(|application| {
        let window = MainWindow::new(application);
        match AppServices::new() {
            Ok(services) => window.connect(services),
            Err(error) => window.status.set_error(&error.to_string()),
        }
        window.window.present();
    });
    application.run();
}

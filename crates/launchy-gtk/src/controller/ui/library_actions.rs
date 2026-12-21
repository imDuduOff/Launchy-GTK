use crate::controller::AppServices;
use crate::view::MainWindow;
use gtk::prelude::*;

pub fn connect(window: &MainWindow, services: AppServices) {
    let refresh_window = window.clone();
    let refresh_services = services.clone();
    window.refresh_button.connect_clicked(move |_| {
        refresh_window.refresh(&refresh_services);
    });

    let library_window = window.clone();
    window.add_button.connect_clicked(move |_| {
        library_window.show_library();
        library_window.title_entry.grab_focus();
    });

    let download_window = window.clone();
    window.download_button.connect_clicked(move |_| {
        download_window.show_library();
        download_window.remote_id_entry.grab_focus();
    });

    let add_window = window.clone();
    let add_services = services.clone();
    window.add_confirm_button.connect_clicked(move |_| {
        let title = add_window.title_entry.text().to_string();
        let executable = add_window.executable_entry.text().to_string();
        match add_services.library.add_local(title, executable) {
            Ok(game) => {
                add_window.title_entry.set_text("");
                add_window.executable_entry.set_text("");
                add_window
                    .status
                    .set_message(&format!("{} ajouté", game.title));
                add_window.refresh(&add_services);
            }
            Err(error) => add_window.status.set_error(&error.to_string()),
        }
    });
}

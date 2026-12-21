use crate::controller::AppServices;
use crate::view::MainWindow;
use gtk::prelude::*;
use launchy_core::model::DownloadRequest;
use std::sync::mpsc::TryRecvError;
use std::time::Duration;

pub fn connect(window: &MainWindow, services: AppServices) {
    let download_window = window.clone();
    let download_services = services.clone();
    window.download_confirm_button.connect_clicked(move |_| {
        let remote_id = download_window.remote_id_entry.text().to_string();
        let title = download_window.remote_title_entry.text().to_string();
        let file_name = download_window.file_name_entry.text().to_string();
        let entered_destination = download_window.destination_entry.text().to_string();
        let destination = if entered_destination.trim().is_empty() {
            download_services.download.default_destination()
        } else {
            entered_destination
        };
        let request = DownloadRequest::new(remote_id, title, file_name, destination);
        let controller = download_services.download.clone();
        let status = download_window.status.clone();
        let result_window = download_window.clone();
        let result_services = download_services.clone();
        let (sender, receiver) = std::sync::mpsc::channel();
        status.set_message("Téléchargement en cours...");
        std::thread::spawn(move || {
            let result = controller
                .download(&request)
                .map_err(|error| error.to_string());
            let _ = sender.send(result);
        });
        glib::timeout_add_local(Duration::from_millis(200), move || {
            match receiver.try_recv() {
                Ok(Ok(item)) => {
                    let _ = result_services.library.add_downloaded(&item.request);
                    result_window
                        .status
                        .set_message(&format!("{} téléchargé", item.request.title));
                    result_window.refresh(&result_services);
                    glib::ControlFlow::Break
                }
                Ok(Err(error)) => {
                    result_window.status.set_error(&error);
                    glib::ControlFlow::Break
                }
                Err(TryRecvError::Empty) => glib::ControlFlow::Continue,
                Err(TryRecvError::Disconnected) => {
                    result_window
                        .status
                        .set_error("Le téléchargement a été interrompu");
                    glib::ControlFlow::Break
                }
            }
        });
    });
}

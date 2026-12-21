use crate::controller::AppServices;
use crate::view::MainWindow;
use gtk::prelude::*;

pub fn connect(window: &MainWindow, services: AppServices) {
    let onboarding_window = window.clone();
    let onboarding_services = services.clone();
    window.continue_button.connect_clicked(move |_| {
        let wallpaper = onboarding_window.wallpaper_picker.selected();
        match onboarding_services.onboarding.select_wallpaper(wallpaper) {
            Ok(_) => {
                onboarding_window.show_library();
                onboarding_window.refresh(&onboarding_services);
            }
            Err(error) => onboarding_window.status.set_error(&error.to_string()),
        }
    });
}

#![allow(deprecated)]

use gtk4::prelude::*;
use gtk4::{FileChooserAction, FileChooserDialog, FileFilter, ResponseType, Window};
use std::path::PathBuf;

pub fn window_for(widget: &impl IsA<gtk4::Widget>) -> Option<Window> {
    widget
        .root()
        .and_then(|root| root.downcast::<Window>().ok())
}

#[allow(deprecated)]
pub fn choose_folder(parent: &Window, title: &str, on_choice: impl Fn(PathBuf) + 'static) {
    let dialog = FileChooserDialog::new(
        Some(title),
        Some(parent),
        FileChooserAction::SelectFolder,
        &[
            ("Annuler", ResponseType::Cancel),
            ("Choisir", ResponseType::Accept),
        ],
    );
    dialog.connect_response(move |dialog, response| {
        if response == ResponseType::Accept {
            if let Some(file) = dialog.file() {
                if let Some(path) = file.path() {
                    on_choice(path);
                }
            }
        }
        dialog.close();
    });
    dialog.present();
}

#[allow(deprecated)]
pub fn choose_file(
    parent: &Window,
    title: &str,
    patterns: &[&str],
    on_choice: impl Fn(PathBuf) + 'static,
) {
    let dialog = FileChooserDialog::new(
        Some(title),
        Some(parent),
        FileChooserAction::Open,
        &[
            ("Annuler", ResponseType::Cancel),
            ("Choisir", ResponseType::Accept),
        ],
    );
    let filter = FileFilter::new();
    for pattern in patterns {
        filter.add_pattern(pattern);
    }
    dialog.add_filter(&filter);
    dialog.connect_response(move |dialog, response| {
        if response == ResponseType::Accept {
            if let Some(file) = dialog.file() {
                if let Some(path) = file.path() {
                    on_choice(path);
                }
            }
        }
        dialog.close();
    });
    dialog.present();
}

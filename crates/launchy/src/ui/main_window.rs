use super::pages::{DownloadsPage, LibraryPage, OnboardingPage, SettingsPage};
use super::widgets::{choose_file, window_for};
use crate::services;
use crate::state::AppState;
use gtk4::prelude::*;
use gtk4::{glib, Box, Button, Orientation, Stack, StackSwitcher};
use libadwaita as adw;
use libadwaita::prelude::*;
use std::cell::RefCell;
use std::rc::Rc;

pub fn build(app: &adw::Application, state: Rc<RefCell<AppState>>) -> adw::ApplicationWindow {
    let window = adw::ApplicationWindow::builder()
        .application(app)
        .title("Launchy")
        .default_width(1280)
        .default_height(800)
        .build();
    let first_run = !state.borrow().config_store.exists();
    let toolbar = adw::ToolbarView::new();
    let header = adw::HeaderBar::new();
    let title = adw::WindowTitle::new("Launchy", "Bibliothèque de jeux");
    header.set_title_widget(Some(&title));
    let add = Button::with_label("Ajouter");
    add.add_css_class("suggested-action");
    header.pack_end(&add);
    toolbar.add_top_bar(&header);
    let stack = Stack::new();
    stack.set_vexpand(true);
    let switcher = StackSwitcher::new();
    switcher.set_stack(Some(&stack));
    let on_launch = launch_callback(state.clone(), window.clone());
    let library = LibraryPage::new(state.clone(), on_launch);
    let downloads = DownloadsPage::new(state.clone());
    let settings = SettingsPage::new(state.clone());
    let onboarding = OnboardingPage::new(
        state.clone(),
        Rc::new({
            let stack = stack.clone();
            let switcher = switcher.clone();
            move || {
                stack.set_visible_child_name("library");
                switcher.set_visible(true);
            }
        }),
    );
    stack.add_named(&library.root, Some("library"));
    stack.add_named(&downloads.root, Some("downloads"));
    stack.add_named(&settings.root, Some("settings"));
    stack.add_named(&onboarding.root, Some("onboarding"));
    let content = Box::new(Orientation::Vertical, 0);
    content.append(&switcher);
    content.append(&stack);
    toolbar.set_content(Some(&content));
    window.set_content(Some(&toolbar));
    if first_run {
        stack.set_visible_child_name("onboarding");
        switcher.set_visible(false);
    } else {
        stack.set_visible_child_name("library");
    }
    add.connect_clicked({
        let window = window.clone();
        let state = state.clone();
        let library = library.clone();
        move |_| {
            let window = window.clone();
            let state = state.clone();
            let library = library.clone();
            let Some(parent) = window_for(&window) else {
                return;
            };
            choose_file(
                &parent,
                "Ajouter un exécutable",
                &["*"],
                move |path| match state.borrow_mut().add_executable(path) {
                    Ok(_) => library.refresh(),
                    Err(error) => show_error(&window, &error.to_string()),
                },
            );
        }
    });
    window
}

fn launch_callback(
    state: Rc<RefCell<AppState>>,
    window: adw::ApplicationWindow,
) -> Rc<dyn Fn(String)> {
    Rc::new(move |id| {
        let launched = {
            let state = state.borrow();
            let Some(game) = state.catalog.get(&id).cloned() else {
                show_error(&window, "Ce jeu est introuvable.");
                return;
            };
            services::games::launch(&game, &state.config, &state.paths)
        };
        match launched {
            Ok(running) => {
                let (sender, receiver) = std::sync::mpsc::channel();
                std::thread::spawn(move || {
                    let result = running.wait().map(|elapsed| elapsed.as_secs());
                    let _ = sender.send(result);
                });
                let state = state.clone();
                let game_id = id.clone();
                glib::timeout_add_local(std::time::Duration::from_millis(250), move || {
                    match receiver.try_recv() {
                        Ok(Ok(seconds)) => {
                            let result = {
                                let mut state = state.borrow_mut();
                                state
                                    .catalog
                                    .record_launch(&game_id, seconds)
                                    .and_then(|_| state.save())
                            };
                            if let Err(error) = result {
                                eprintln!("impossible de mettre à jour le temps de jeu: {error}");
                            }
                            glib::ControlFlow::Break
                        }
                        Ok(Err(error)) => {
                            eprintln!("erreur pendant le jeu: {error}");
                            glib::ControlFlow::Break
                        }
                        Err(std::sync::mpsc::TryRecvError::Empty) => glib::ControlFlow::Continue,
                        Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                            glib::ControlFlow::Break
                        }
                    }
                });
            }
            Err(error) => show_error(&window, &error.to_string()),
        }
    })
}

fn show_error(window: &adw::ApplicationWindow, message: &str) {
    let dialog = adw::MessageDialog::new(Some(window), Some("Launchy"), Some(message));
    dialog.add_response("close", "Fermer");
    dialog.connect_response(None, |dialog, _| dialog.close());
    dialog.present();
}

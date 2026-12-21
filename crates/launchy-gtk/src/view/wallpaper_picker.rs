use crate::assets;
use gtk::prelude::*;
use launchy_core::model::Wallpaper;
use std::cell::Cell;
use std::rc::Rc;

#[derive(Clone)]
pub struct WallpaperPicker {
    pub widget: gtk::Box,
    pub picture: gtk::Picture,
    selected: Rc<Cell<Wallpaper>>,
}

impl WallpaperPicker {
    pub fn new(initial: Wallpaper) -> Self {
        let widget = gtk::Box::new(gtk::Orientation::Vertical, 12);
        widget.add_css_class("wallpaper-picker");
        let picture = gtk::Picture::for_filename(assets::wallpaper_path(initial));
        picture.set_size_request(640, 240);
        picture.add_css_class("wallpaper-preview");
        widget.append(&picture);
        let choices = gtk::Box::new(gtk::Orientation::Horizontal, 8);
        let selected = Rc::new(Cell::new(initial));
        for wallpaper in Wallpaper::ALL {
            let button = gtk::Button::with_label(wallpaper.label());
            button.add_css_class("wallpaper-choice");
            let picture = picture.clone();
            let selected = selected.clone();
            button.connect_clicked(move |_| {
                selected.set(wallpaper);
                Self::apply(&picture, wallpaper);
            });
            choices.append(&button);
        }
        widget.append(&choices);
        Self {
            widget,
            picture,
            selected,
        }
    }

    pub fn selected(&self) -> Wallpaper {
        self.selected.get()
    }

    pub fn select(&self, wallpaper: Wallpaper) {
        self.selected.set(wallpaper);
        Self::apply(&self.picture, wallpaper);
    }

    fn apply(picture: &gtk::Picture, wallpaper: Wallpaper) {
        let path = assets::wallpaper_path(wallpaper);
        picture.set_filename(Some(path.to_string_lossy().as_ref()));
    }
}

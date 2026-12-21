use super::super::icons;
use gtk4::prelude::*;
use gtk4::{Align, Box, Label, Orientation};

pub fn empty_state(title: &str, message: &str) -> Box {
    let root = Box::new(Orientation::Vertical, 12);
    root.set_halign(Align::Center);
    root.set_valign(Align::Center);
    root.set_vexpand(true);
    root.add_css_class("empty-state");
    root.append(&icons::image(icons::LIBRARY));
    let title = Label::new(Some(title));
    title.add_css_class("title-3");
    let message = Label::new(Some(message));
    message.add_css_class("dim-label");
    message.set_wrap(true);
    root.append(&title);
    root.append(&message);
    root
}

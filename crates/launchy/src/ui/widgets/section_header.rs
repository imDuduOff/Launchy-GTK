use gtk4::prelude::*;
use gtk4::{Align, Box, Label, Orientation};

pub fn section_header(title: &str, subtitle: &str) -> Box {
    let root = Box::new(Orientation::Vertical, 6);
    root.set_margin_top(12);
    root.set_margin_bottom(12);
    let title = Label::new(Some(title));
    title.set_halign(Align::Start);
    title.add_css_class("title-2");
    let subtitle = Label::new(Some(subtitle));
    subtitle.set_halign(Align::Start);
    subtitle.add_css_class("dim-label");
    subtitle.set_wrap(true);
    root.append(&title);
    root.append(&subtitle);
    root
}

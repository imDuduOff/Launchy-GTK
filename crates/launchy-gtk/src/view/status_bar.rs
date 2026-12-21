use gtk::prelude::*;

#[derive(Clone)]
pub struct StatusBar {
    pub widget: gtk::Label,
}

impl StatusBar {
    pub fn new() -> Self {
        let widget = gtk::Label::new(Some("Prêt"));
        widget.set_xalign(0.0);
        widget.add_css_class("status-bar");
        Self { widget }
    }

    pub fn set_message(&self, message: &str) {
        self.widget.remove_css_class("status-error");
        self.widget.set_text(message);
    }

    pub fn set_error(&self, message: &str) {
        self.widget.add_css_class("status-error");
        self.widget.set_text(message);
    }
}

impl Default for StatusBar {
    fn default() -> Self {
        Self::new()
    }
}

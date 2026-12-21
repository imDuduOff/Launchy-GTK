use gtk4::{gdk, glib, CssProvider};

pub fn load() -> Result<(), glib::Error> {
    let provider = CssProvider::new();
    provider.load_from_data(include_str!("../../resources/ui/launchy.css"));
    if let Some(display) = gdk::Display::default() {
        gtk4::style_context_add_provider_for_display(
            &display,
            &provider,
            gtk4::STYLE_PROVIDER_PRIORITY_APPLICATION,
        );
    }
    Ok(())
}

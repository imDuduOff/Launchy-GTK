pub fn load() {
    let css = [
        include_str!("../../resources/css/application.css"),
        include_str!("../../resources/css/onboarding.css"),
        include_str!("../../resources/css/game_cards.css"),
        include_str!("../../resources/css/responsive.css"),
    ]
    .join(
        "
",
    );
    if let Some(display) = gdk::Display::default() {
        let provider = gtk::CssProvider::new();
        provider.load_from_string(&css);
        gtk::style_context_add_provider_for_display(
            &display,
            &provider,
            gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
        );
    }
}

use launchy_core::model::Theme;

pub fn css_class(theme: Theme) -> &'static str {
    match theme {
        Theme::System => "theme-system",
        Theme::Dark => "theme-dark",
        Theme::Light => "theme-light",
    }
}

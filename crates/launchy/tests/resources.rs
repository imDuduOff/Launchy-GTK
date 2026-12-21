use launchy::ui::icons;

#[test]
fn embedded_icons_are_svg_documents() {
    let resources = [
        icons::LAUNCHY,
        icons::ADD,
        icons::BROWSE,
        icons::DOWNLOAD,
        icons::LAUNCH,
        icons::SETTINGS,
        icons::LIBRARY,
        icons::CONTROLLER,
        icons::FOLDER,
        icons::WALLPAPER,
        icons::REFRESH,
        icons::INFO,
        icons::SUCCESS,
        icons::WARNING,
        icons::ERROR,
        icons::CRITICAL,
    ];
    for resource in resources {
        let source = std::str::from_utf8(resource).unwrap();
        assert!(source.contains("<svg"));
        assert!(source.contains("</svg>"));
    }
}

#[test]
fn stylesheet_has_no_remote_imports() {
    let css = include_str!("../resources/ui/launchy.css");
    assert!(!css.contains("@import"));
    assert!(!css.contains("http://"));
    assert!(!css.contains("https://"));
}

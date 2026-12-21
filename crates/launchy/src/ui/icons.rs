use gtk4::gdk_pixbuf::prelude::*;
use gtk4::{gdk, gdk_pixbuf, Image};

pub const LAUNCHY: &[u8] = include_bytes!("../../resources/icons/brand/launchy.svg");
pub const ADD: &[u8] = include_bytes!("../../resources/icons/actions/add.svg");
pub const BROWSE: &[u8] = include_bytes!("../../resources/icons/actions/browse.svg");
pub const DOWNLOAD: &[u8] = include_bytes!("../../resources/icons/actions/download.svg");
pub const LAUNCH: &[u8] = include_bytes!("../../resources/icons/actions/launch.svg");
pub const SETTINGS: &[u8] = include_bytes!("../../resources/icons/actions/settings.svg");
pub const LIBRARY: &[u8] = include_bytes!("../../resources/icons/games/library.svg");
pub const CONTROLLER: &[u8] = include_bytes!("../../resources/icons/games/controller.svg");
pub const FOLDER: &[u8] = include_bytes!("../../resources/icons/games/folder.svg");
pub const WALLPAPER: &[u8] = include_bytes!("../../resources/icons/games/wallpaper.svg");
pub const REFRESH: &[u8] = include_bytes!("../../resources/icons/games/refresh.svg");
pub const INFO: &[u8] = include_bytes!("../../resources/icons/status/info.svg");
pub const SUCCESS: &[u8] = include_bytes!("../../resources/icons/status/success.svg");
pub const WARNING: &[u8] = include_bytes!("../../resources/icons/status/warning.svg");
pub const ERROR: &[u8] = include_bytes!("../../resources/icons/status/error.svg");
pub const CRITICAL: &[u8] = include_bytes!("../../resources/icons/status/critical.svg");

pub fn image(bytes: &[u8]) -> Image {
    let image = match svg_texture(bytes) {
        Some(texture) => Image::from_paintable(Some(&texture)),
        None => Image::from_icon_name("image-x-generic"),
    };
    image.set_pixel_size(20);
    image
}

fn svg_texture(bytes: &[u8]) -> Option<gdk::Texture> {
    let loader = gdk_pixbuf::PixbufLoader::with_type("image/svg+xml").ok()?;
    loader.write(bytes).ok()?;
    loader.close().ok()?;
    let pixbuf = loader.pixbuf()?;
    Some(gdk::Texture::for_pixbuf(&pixbuf))
}

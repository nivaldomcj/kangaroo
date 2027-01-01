//! The tray icon and its menu, which is all of Kangaroo that shows.

use std::error::Error;
use std::io::Cursor;

use tray_icon::menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem};
use tray_icon::{Icon, TrayIcon, TrayIconBuilder};

// The ids of the menu items.
pub const HDMI_1: &str = "hdmi-1";
pub const HDMI_2: &str = "hdmi-2";
pub const LOGIN: &str = "login";
pub const QUIT: &str = "quit";

#[cfg(target_os = "macos")]
const ICON: &[u8] = include_bytes!("../assets/icons/tray-macos.png");
#[cfg(not(target_os = "macos"))]
const ICON: &[u8] = include_bytes!("../assets/icons/tray-windows.png");

pub struct Tray {
    /// The icon is in the tray for as long as this is kept.
    _icon: TrayIcon,
    pub login: CheckMenuItem,
}

pub fn build() -> Result<Tray, Box<dyn Error>> {
    let login = CheckMenuItem::with_id(LOGIN, "Start at login", true, false, None);
    let menu = Menu::with_items(&[
        &MenuItem::with_id(HDMI_1, "Switch to HDMI 1", true, None),
        &MenuItem::with_id(HDMI_2, "Switch to HDMI 2", true, None),
        &PredefinedMenuItem::separator(),
        &login,
        &MenuItem::with_id(QUIT, "Quit", true, None),
    ])?;
    let (rgba, width, height) = decode(ICON)?;
    let icon = Icon::from_rgba(rgba, width, height)?;

    let tray = TrayIconBuilder::new()
        .with_tooltip("Kangaroo")
        .with_menu(Box::new(menu));
    // A template: macOS draws it black or white to suit the menu bar.
    #[cfg(target_os = "macos")]
    let tray = tray.with_icon_templated(icon);
    #[cfg(not(target_os = "macos"))]
    let tray = tray.with_icon(icon);
    Ok(Tray {
        _icon: tray.build()?,
        login,
    })
}

/// The pixels of an 8-bit RGBA PNG, with its width and height.
fn decode(file: &[u8]) -> Result<(Vec<u8>, u32, u32), Box<dyn Error>> {
    let mut reader = png::Decoder::new(Cursor::new(file)).read_info()?;
    let size = reader.output_buffer_size().ok_or("the icon is too large")?;
    let mut rgba = vec![0; size];
    let info = reader.next_frame(&mut rgba)?;
    rgba.truncate(info.buffer_size());
    Ok((rgba, info.width, info.height))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Both systems' icons, so that one can't break unseen on the other.
    #[test]
    fn icons_are_rgba_of_the_right_size() {
        for (file, side) in [
            (&include_bytes!("../assets/icons/tray-macos.png")[..], 36),
            (&include_bytes!("../assets/icons/tray-windows.png")[..], 32),
        ] {
            let (rgba, width, height) = decode(file).unwrap();
            assert_eq!((width, height), (side, side));
            assert_eq!(rgba.len() as u32, side * side * 4);
        }
    }
}

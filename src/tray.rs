//! The tray icon and its menu, which is all of Kangaroo that shows.

use std::error::Error;
use std::io::Cursor;

use tray_icon::menu::accelerator::Accelerator;
use tray_icon::menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem};
use tray_icon::{Icon, TrayIcon, TrayIconBuilder};

use crate::monitor::Input;
use crate::shortcuts::shortcut;

#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "macos")]
use macos as system;
#[cfg(windows)]
mod windows;
#[cfg(windows)]
use windows as system;

pub use system::watch;

// The ids of the menu items.
pub const HDMI_1: &str = "hdmi-1";
pub const HDMI_2: &str = "hdmi-2";
pub const LOGIN: &str = "login";
pub const QUIT: &str = "quit";

// Each system uses one of them, and the tests look at both.
#[cfg(any(target_os = "macos", test))]
const ICON_MACOS: &[u8] = include_bytes!("../assets/icons/tray-macos.png");
#[cfg(any(windows, test))]
const ICON_WINDOWS: &[u8] = include_bytes!("../assets/icons/tray-windows.png");

pub struct Tray {
    /// The icon is in the tray for as long as this is kept.
    icon: TrayIcon,
    pub login: CheckMenuItem,
}

impl Tray {
    /// Paints the icon again, to suit the taskbar's colour.
    pub fn repaint(&self) -> Result<(), Box<dyn Error>> {
        system::repaint(&self.icon)
    }
}

struct Image {
    rgba: Vec<u8>,
    width: u32,
    height: u32,
}

/// The menu shows the shortcuts of these inputs, which should be those that work.
pub fn build(shortcuts: &[Input]) -> Result<Tray, Box<dyn Error>> {
    let keys = |input| {
        let shortcut = shortcuts.contains(&input).then(|| shortcut(input))?;
        Some(Accelerator::new(shortcut.mods, shortcut.key))
    };
    let login = CheckMenuItem::with_id(LOGIN, "Start at login", true, false, None);
    let menu = Menu::with_items(&[
        &MenuItem::with_id(HDMI_1, "Switch to HDMI 1", true, keys(Input::Hdmi1)),
        &MenuItem::with_id(HDMI_2, "Switch to HDMI 2", true, keys(Input::Hdmi2)),
        &PredefinedMenuItem::separator(),
        &login,
        &MenuItem::with_id(QUIT, "Quit", true, None),
    ])?;

    let tray = TrayIconBuilder::new()
        .with_tooltip("Kangaroo")
        .with_menu(Box::new(menu));
    Ok(Tray {
        icon: system::with_icon(tray)?.build()?,
        login,
    })
}

fn icon(image: Image) -> Result<Icon, Box<dyn Error>> {
    Ok(Icon::from_rgba(image.rgba, image.width, image.height)?)
}

/// Reads an 8-bit RGBA PNG.
fn decode(file: &[u8]) -> Result<Image, Box<dyn Error>> {
    let mut reader = png::Decoder::new(Cursor::new(file)).read_info()?;
    let size = reader.output_buffer_size().ok_or("the icon is too large")?;
    let mut rgba = vec![0; size];
    let info = reader.next_frame(&mut rgba)?;
    rgba.truncate(info.buffer_size());
    Ok(Image {
        rgba,
        width: info.width,
        height: info.height,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Both systems' icons, so that one can't break unseen on the other.
    #[test]
    fn icons_are_rgba_of_the_right_size() {
        for (file, side) in [(ICON_MACOS, 36), (ICON_WINDOWS, 32)] {
            let image = decode(file).unwrap();
            assert_eq!((image.width, image.height), (side, side));
            assert_eq!(image.rgba.len() as u32, side * side * 4);
        }
    }
}

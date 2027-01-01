//! The menu bar of macOS.

use std::error::Error;

use tray_icon::{TrayIcon, TrayIconBuilder};

/// A template: macOS draws it black or white to suit the menu bar.
pub fn with_icon(tray: TrayIconBuilder) -> Result<TrayIconBuilder, Box<dyn Error>> {
    let icon = super::icon(super::decode(super::ICON_MACOS)?)?;
    Ok(tray.with_icon_templated(icon))
}

/// Nothing to do, because the icon is a template.
pub fn repaint(_icon: &TrayIcon) -> Result<(), Box<dyn Error>> {
    Ok(())
}

/// Nothing to watch, because the icon is a template.
pub fn watch(_changed: impl Fn() + Send + 'static) {}

//! The notification area of Windows. It shows an icon as it is, so Kangaroo
//! paints it black or white to suit the taskbar.

use std::error::Error;
use std::{io, ptr, thread};

use tray_icon::{TrayIcon, TrayIconBuilder};
use windows_registry::{CURRENT_USER, Key, Result as RegistryResult};
use windows_sys::Win32::System::Registry::{REG_NOTIFY_CHANGE_LAST_SET, RegNotifyChangeKeyValue};

use super::Image;
use crate::log;

const COLOURS: &str = r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize";
/// The taskbar's. Programs have another one, and the user may mix them.
const LIGHT: &str = "SystemUsesLightTheme";

pub fn with_icon(tray: TrayIconBuilder) -> Result<TrayIconBuilder, Box<dyn Error>> {
    Ok(tray.with_icon(icon()?))
}

/// Paints the icon again, for the taskbar as it is now.
pub fn repaint(tray: &TrayIcon) -> Result<(), Box<dyn Error>> {
    Ok(tray.set_icon(Some(icon()?))?)
}

fn icon() -> Result<tray_icon::Icon, Box<dyn Error>> {
    let light = taskbar_is_light().unwrap_or_else(|error| {
        log::line(format_args!("the taskbar's colour can't be read, {error}"));
        true
    });
    super::icon(painted(super::decode(super::ICON_WINDOWS)?, light))
}

fn taskbar_is_light() -> RegistryResult<bool> {
    Ok(CURRENT_USER.open(COLOURS)?.get_u32(LIGHT)? != 0)
}

/// Black on a light taskbar, white on a dark one. How much of a pixel is covered
/// stays as it is.
fn painted(mut image: Image, light: bool) -> Image {
    let colour = if light { 0 } else { 255 };
    for pixel in image.rgba.as_chunks_mut::<4>().0 {
        pixel[..3].fill(colour);
    }
    image
}

/// Calls `changed`, on a thread of its own, each time the user changes the
/// colours.
pub fn watch(changed: impl Fn() + Send + 'static) {
    thread::spawn(move || {
        let result = CURRENT_USER
            .open(COLOURS)
            .map_err(io::Error::other)
            .and_then(|colours| {
                loop {
                    // The same key each time: Windows remembers for it what
                    // changed between two calls.
                    wait_for_change(&colours)?;
                    changed();
                }
            });
        let Err::<(), _>(error) = result else { return };
        log::line(format_args!(
            "the icon won't follow the taskbar's colour, {error}"
        ));
    });
}

fn wait_for_change(key: &Key) -> io::Result<()> {
    // SAFETY: the key is open for as long as `key` is borrowed, which is the whole
    // call, because without an event (null and 0) it only returns after a change.
    let code = unsafe {
        RegNotifyChangeKeyValue(
            key.as_raw(),
            0,
            REG_NOTIFY_CHANGE_LAST_SET,
            ptr::null_mut(),
            0,
        )
    };
    match code {
        0 => Ok(()),
        code => Err(io::Error::from_raw_os_error(code as i32)),
    }
}

#[cfg(test)]
mod tests {
    use std::sync::mpsc::{self, RecvTimeoutError};
    use std::time::Duration;

    use super::*;

    #[test]
    fn the_icon_is_black_or_white_in_the_same_shape() {
        let image = || Image {
            rgba: vec![9, 9, 9, 0, 50, 60, 70, 128, 1, 2, 3, 255],
            width: 3,
            height: 1,
        };
        let white = [255, 255, 255, 0, 255, 255, 255, 128, 255, 255, 255, 255];
        assert_eq!(
            painted(image(), true).rgba,
            [0, 0, 0, 0, 0, 0, 0, 128, 0, 0, 0, 255]
        );
        assert_eq!(painted(image(), false).rgba, white);
    }

    /// In a key of its own, so that the user's colours stay.
    #[test]
    fn each_change_is_noticed_and_nothing_else() {
        let path = format!(r"Software\Kangaroo test colours {}", std::process::id());
        let key = CURRENT_USER.create(&path).unwrap();
        let (wait, waits) = mpsc::channel();
        let (sender, changes) = mpsc::channel();
        let watched = path.clone();
        let watcher = thread::spawn(move || {
            let watched = CURRENT_USER.open(watched).unwrap();
            for () in waits {
                let result = wait_for_change(&watched).map_err(|error| error.to_string());
                sender.send(result).unwrap();
            }
        });
        let next = |milliseconds| changes.recv_timeout(Duration::from_millis(milliseconds));

        wait.send(()).unwrap();
        assert_eq!(next(500), Err(RecvTimeoutError::Timeout));
        // More than once, should a slow computer not have begun to wait by now.
        let noticed = (0..50).any(|value| {
            key.set_u32(LIGHT, value).unwrap();
            next(100) == Ok(Ok(()))
        });
        assert!(noticed);

        // Changed while nobody waits, it is noticed by the next call. The value has
        // to be a new one: writing the same again is no change.
        key.set_u32(LIGHT, 50).unwrap();
        wait.send(()).unwrap();
        assert_eq!(next(5000), Ok(Ok(())));

        drop(wait);
        watcher.join().unwrap();
        CURRENT_USER.remove_tree(&path).unwrap();
    }
}

//! Kangaroo: small desk tools in the system tray.

// Without this, Windows opens a console window beside the tray icon.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod log;
mod login;
mod monitor;
mod shortcuts;
mod single;
mod tray;

use std::fs::TryLockError;
use std::sync::Arc;
use std::time::Instant;

use global_hotkey::GlobalHotKeyEvent;
use tao::event::{Event, StartCause};
use tao::event_loop::{ControlFlow, EventLoopBuilder};
use tray_icon::TrayIconEvent;
use tray_icon::menu::{CheckMenuItem, MenuEvent};

use monitor::Input;
use shortcuts::{Requests, Way};

/// What the user does, on its way into the event loop.
enum Action {
    /// The pointer reaches the icon, so the menu may open next.
    Approach,
    Click(MenuEvent),
    /// The taskbar may have another colour now.
    Repaint,
    Shortcut(GlobalHotKeyEvent),
}

fn main() {
    log::crashes();
    // Kept until the end: it is what tells a second copy that this one runs.
    let _running = match log::folder()
        .map_err(TryLockError::Error)
        .and_then(|folder| single::only_copy(&folder))
    {
        Ok(lock) => Some(lock),
        Err(TryLockError::WouldBlock) => {
            log::line("Kangaroo runs already, so this second copy ends");
            return;
        }
        // Two copies are better than none.
        Err(TryLockError::Error(error)) => {
            log::line(format_args!("can't tell whether a copy runs, {error}"));
            None
        }
    };
    log::line(concat!("Kangaroo ", env!("CARGO_PKG_VERSION"), " starts"));

    #[allow(unused_mut)] // Only macOS changes it.
    let mut event_loop = EventLoopBuilder::<Action>::with_user_event().build();

    // No Dock icon, and starting never takes the focus.
    #[cfg(target_os = "macos")]
    {
        use tao::platform::macos::{ActivationPolicy, EventLoopExtMacOS};
        event_loop.set_activation_policy(ActivationPolicy::Accessory);
        event_loop.set_activate_ignoring_other_apps(false);
    }

    // Clicks and shortcuts are reported outside the loop. Sending them in wakes
    // it. That only fails when the loop has ended, and Kangaroo with it.
    let proxy = event_loop.create_proxy();
    MenuEvent::set_event_handler(Some(Arc::new(move |event| {
        let _ = proxy.send_event(Action::Click(event));
    })));
    let proxy = event_loop.create_proxy();
    TrayIconEvent::set_event_handler(Some(move |event| {
        if let TrayIconEvent::Enter { .. } = event {
            let _ = proxy.send_event(Action::Approach);
        }
    }));
    let proxy = event_loop.create_proxy();
    tray::watch(move || {
        let _ = proxy.send_event(Action::Repaint);
    });
    let proxy = event_loop.create_proxy();
    GlobalHotKeyEvent::set_event_handler(Some(move |event| {
        let _ = proxy.send_event(Action::Shortcut(event));
    }));

    let mut tray = None;
    let mut shortcuts = None;
    let mut requests = Requests::default();
    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;
        match event {
            // macOS wants the icon created once the loop is running, and both
            // systems want the shortcuts on the loop's thread.
            Event::NewEvents(StartCause::Init) => {
                let working = match shortcuts::register() {
                    Ok((manager, working)) => {
                        shortcuts = Some(manager);
                        working
                    }
                    Err(error) => {
                        log::line(format_args!("the shortcuts don't work, {error}"));
                        Vec::new()
                    }
                };
                let built = tray::build(&working).expect("the tray icon can't be created");
                show_login(&built.login);
                tray = Some(built);
            }
            // The user may have changed it in the system meanwhile.
            Event::UserEvent(Action::Approach) => {
                if let Some(tray) = &tray {
                    show_login(&tray.login);
                }
            }
            Event::UserEvent(Action::Click(click)) => match click.id.as_ref() {
                tray::HDMI_1 => switch_to(Input::Hdmi1, Way::Menu, &mut requests),
                tray::HDMI_2 => switch_to(Input::Hdmi2, Way::Menu, &mut requests),
                tray::LOGIN => {
                    if let Some(tray) = &tray {
                        set_login(&tray.login);
                    }
                }
                tray::QUIT => {
                    // Windows leaves a dead icon behind unless it is removed first.
                    tray.take();
                    shortcuts.take();
                    *control_flow = ControlFlow::Exit;
                }
                _ => {}
            },
            Event::UserEvent(Action::Repaint) => {
                if let Some(Err(error)) = tray.as_ref().map(tray::Tray::repaint) {
                    log::line(format_args!("the icon can't be painted, {error}"));
                }
            }
            Event::UserEvent(Action::Shortcut(event)) => {
                if let Some(input) = shortcuts::requested(event) {
                    switch_to(input, Way::Shortcut, &mut requests);
                }
            }
            // Also when the computer is shut down. If this line is missing before
            // the next start, Kangaroo crashed or was killed.
            Event::LoopDestroyed => log::line("Kangaroo ends"),
            _ => {}
        }
    });
}

fn switch_to(input: Input, way: Way, requests: &mut Requests) {
    if requests.is_echo(input, way, Instant::now()) {
        log::line(format_args!(
            "{input}: one press counted twice, so not sent again"
        ));
        return;
    }
    match monitor::switch_to(input) {
        Ok(()) => log::line(format_args!("{input}: sent to the monitor")),
        Err(error) => log::line(format_args!("{input}: not sent, {error}")),
    }
    requests.done(input, way, Instant::now());
}

/// Does what the checkbox shows after the click, then shows what came of it.
fn set_login(checkbox: &CheckMenuItem) {
    let wanted = checkbox.is_checked();
    match login::set(wanted) {
        Ok(()) => log::line(format_args!("start at login: {wanted}")),
        Err(error) => log::line(format_args!("start at login: not changed, {error}")),
    }
    show_login(checkbox);
}

fn show_login(checkbox: &CheckMenuItem) {
    let on = login::is_on().unwrap_or_else(|error| {
        log::line(format_args!("start at login: can't be read, {error}"));
        false
    });
    checkbox.set_checked(on);
}

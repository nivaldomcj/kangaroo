//! Kangaroo: small desk tools in the system tray.

// Without this, Windows opens a console window beside the tray icon.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod monitor;
mod shortcuts;
mod tray;

use std::sync::Arc;

use global_hotkey::GlobalHotKeyEvent;
use tao::event::{Event, StartCause};
use tao::event_loop::{ControlFlow, EventLoopBuilder};
use tray_icon::menu::MenuEvent;

use monitor::Input;

/// What the user does, on its way into the event loop.
enum Action {
    Click(MenuEvent),
    Shortcut(GlobalHotKeyEvent),
}

fn main() {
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
    GlobalHotKeyEvent::set_event_handler(Some(move |event| {
        let _ = proxy.send_event(Action::Shortcut(event));
    }));

    let mut tray = None;
    let mut shortcuts = None;
    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;
        match event {
            // macOS wants the icon created once the loop is running, and both
            // systems want the shortcuts on the loop's thread.
            Event::NewEvents(StartCause::Init) => {
                tray = Some(tray::build().expect("the tray icon can't be created"));
                shortcuts = shortcuts::register()
                    .inspect_err(|error| eprintln!("the shortcuts don't work, {error}"))
                    .ok();
            }
            Event::UserEvent(Action::Click(click)) => match click.id.as_ref() {
                tray::HDMI_1 => switch_to(Input::Hdmi1),
                tray::HDMI_2 => switch_to(Input::Hdmi2),
                tray::QUIT => {
                    // Windows leaves a dead icon behind unless it is removed first.
                    tray.take();
                    shortcuts.take();
                    *control_flow = ControlFlow::Exit;
                }
                _ => {}
            },
            Event::UserEvent(Action::Shortcut(event)) => {
                if let Some(input) = shortcuts::requested(event) {
                    switch_to(input);
                }
            }
            _ => {}
        }
    });
}

fn switch_to(input: Input) {
    match monitor::switch_to(input) {
        Ok(()) => eprintln!("{input}: sent to the monitor"),
        Err(error) => eprintln!("{input}: not sent, {error}"),
    }
}

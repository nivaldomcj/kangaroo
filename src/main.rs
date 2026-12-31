//! Kangaroo: small desk tools in the system tray.

// Without this, Windows opens a console window beside the tray icon.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod monitor;
mod tray;

use std::sync::Arc;

use tao::event::{Event, StartCause};
use tao::event_loop::{ControlFlow, EventLoopBuilder};
use tray_icon::menu::MenuEvent;

use monitor::Input;

fn main() {
    #[allow(unused_mut)] // Only macOS changes it.
    let mut event_loop = EventLoopBuilder::<MenuEvent>::with_user_event().build();

    // No Dock icon, and starting never takes the focus.
    #[cfg(target_os = "macos")]
    {
        use tao::platform::macos::{ActivationPolicy, EventLoopExtMacOS};
        event_loop.set_activation_policy(ActivationPolicy::Accessory);
        event_loop.set_activate_ignoring_other_apps(false);
    }

    // The menu reports its clicks outside the loop. Sending them in wakes it.
    let proxy = event_loop.create_proxy();
    MenuEvent::set_event_handler(Some(Arc::new(move |event| {
        // This only fails when the loop has ended, and Kangaroo with it.
        let _ = proxy.send_event(event);
    })));

    let mut tray = None;
    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;
        match event {
            // macOS wants the icon created once the loop is running.
            Event::NewEvents(StartCause::Init) => {
                tray = Some(tray::build().expect("the tray icon can't be created"));
            }
            Event::UserEvent(click) => match click.id.as_ref() {
                tray::HDMI_1 => switch_to(Input::Hdmi1),
                tray::HDMI_2 => switch_to(Input::Hdmi2),
                tray::QUIT => {
                    // Windows leaves a dead icon behind unless it is removed first.
                    tray.take();
                    *control_flow = ControlFlow::Exit;
                }
                _ => {}
            },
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

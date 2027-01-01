//! The keyboard shortcuts, which work in every program.
//!
//! They are shortcuts of the menu too, so that the system shows them there. On
//! macOS one press can then count twice while the menu is open: see [`Requests`].

use std::error::Error;
use std::time::{Duration, Instant};

use global_hotkey::hotkey::{Code, HotKey, Modifiers};
use global_hotkey::{GlobalHotKeyEvent, GlobalHotKeyManager, HotKeyState};

use crate::log;
use crate::monitor::Input;

/// The same two keys on the shared keyboard: the one labelled Alt reaches the
/// Mac as Command. Windows takes AltGr for Ctrl and Alt together, so AltGr with 1
/// or 2 switches as well.
#[cfg(target_os = "macos")]
const MODIFIERS: Modifiers = Modifiers::CONTROL.union(Modifiers::META);
#[cfg(not(target_os = "macos"))]
const MODIFIERS: Modifiers = Modifiers::CONTROL.union(Modifiers::ALT);

const INPUTS: [Input; 2] = [Input::Hdmi1, Input::Hdmi2];

pub fn shortcut(input: Input) -> HotKey {
    let key = match input {
        Input::Hdmi1 => Code::Digit1,
        Input::Hdmi2 => Code::Digit2,
    };
    HotKey::new(Some(MODIFIERS), key)
}

/// Takes the shortcuts, until the manager is dropped, and tells which it got. If
/// another program has one of them, the other one and the menu still work.
pub fn register() -> Result<(GlobalHotKeyManager, Vec<Input>), Box<dyn Error>> {
    let manager = GlobalHotKeyManager::new()?;
    let mut working = Vec::new();
    for input in INPUTS {
        match manager.register(shortcut(input)) {
            Ok(()) => working.push(input),
            Err(error) => log::line(format_args!("{input}: its shortcut doesn't work, {error}")),
        }
    }
    Ok((manager, working))
}

/// The input that was asked for. Letting the keys go is an event too, but asks
/// for nothing.
pub fn requested(event: GlobalHotKeyEvent) -> Option<Input> {
    INPUTS
        .into_iter()
        .find(|input| event.state == HotKeyState::Pressed && event.id == shortcut(*input).id())
}

/// The ways to ask for an input.
#[derive(Clone, Copy, PartialEq)]
pub enum Way {
    Menu,
    Shortcut,
}

/// Tells a new request from the echo of the last one, because the monitor must get
/// one write for each.
#[derive(Default)]
pub struct Requests {
    last: Option<(Input, Way, Instant)>,
}

impl Requests {
    /// Long enough for an echo, and too short to change one's mind.
    const ECHO: Duration = Duration::from_secs(1);

    /// An echo comes the other way: the same way twice is somebody who asks again.
    pub fn is_echo(&self, input: Input, way: Way, now: Instant) -> bool {
        self.last.is_some_and(|(last, last_way, then)| {
            last == input && last_way != way && now.duration_since(then) < Self::ECHO
        })
    }

    /// To be told after the write: while that takes its time, an echo waits.
    pub fn done(&mut self, input: Input, way: Way, now: Instant) {
        self.last = Some((input, way, now));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_shortcuts_are_the_agreed_ones() {
        let modifiers = if cfg!(target_os = "macos") {
            "control+meta"
        } else {
            "control+alt"
        };
        assert_eq!(
            INPUTS.map(|input| shortcut(input).to_string()),
            [format!("{modifiers}+Digit1"), format!("{modifiers}+Digit2")]
        );
    }

    #[test]
    fn only_pressing_asks_for_an_input() {
        for input in INPUTS {
            let id = shortcut(input).id();
            let event = |state| GlobalHotKeyEvent { id, state };
            assert_eq!(requested(event(HotKeyState::Pressed)), Some(input));
            assert_eq!(requested(event(HotKeyState::Released)), None);
        }
        let unknown = GlobalHotKeyEvent {
            id: 0,
            state: HotKeyState::Pressed,
        };
        assert_eq!(requested(unknown), None);
    }
    #[test]
    fn one_press_asks_only_once() {
        use Way::{Menu, Shortcut};

        let start = Instant::now();
        let at = |milliseconds| start + Duration::from_millis(milliseconds);
        for (way, other) in [(Menu, Shortcut), (Shortcut, Menu)] {
            let mut requests = Requests::default();
            assert!(!requests.is_echo(Input::Hdmi1, way, start));
            requests.done(Input::Hdmi1, way, start);
            assert!(requests.is_echo(Input::Hdmi1, other, start));
            assert!(requests.is_echo(Input::Hdmi1, other, at(999)));
            assert!(!requests.is_echo(Input::Hdmi1, other, at(1000)));
            // Pressed again on purpose, such as after a failure.
            assert!(!requests.is_echo(Input::Hdmi1, way, at(1)));
            assert!(!requests.is_echo(Input::Hdmi2, other, at(1)));
        }
    }
}

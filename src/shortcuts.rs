//! The keyboard shortcuts, which work in every program.
//!
//! The menu doesn't show them: as shortcuts of the menu too, they could count
//! twice while it is open, and the monitor would get two writes.

use std::error::Error;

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

fn shortcut(input: Input) -> HotKey {
    let key = match input {
        Input::Hdmi1 => Code::Digit1,
        Input::Hdmi2 => Code::Digit2,
    };
    HotKey::new(Some(MODIFIERS), key)
}

/// Takes the shortcuts, until the result is dropped. If another program has one
/// of them, the other one and the menu still work.
pub fn register() -> Result<GlobalHotKeyManager, Box<dyn Error>> {
    let manager = GlobalHotKeyManager::new()?;
    for input in INPUTS {
        if let Err(error) = manager.register(shortcut(input)) {
            log::line(format_args!("{input}: its shortcut doesn't work, {error}"));
        }
    }
    Ok(manager)
}

/// The input that was asked for. Letting the keys go is an event too, but asks
/// for nothing.
pub fn requested(event: GlobalHotKeyEvent) -> Option<Input> {
    INPUTS
        .into_iter()
        .find(|input| event.state == HotKeyState::Pressed && event.id == shortcut(*input).id())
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
}

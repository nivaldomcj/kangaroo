//! Switches the LG 29WK500-P between its two inputs over DDC/CI.
//!
//! It takes its input on LG's own code `0xF4` and ignores the standard `0x60`.
//! It doesn't answer reliably, so nothing here ever asks for the current input:
//! each request names the input it wants and is sent exactly once.

#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "macos")]
use macos as system;

#[cfg(windows)]
mod windows;
#[cfg(windows)]
use windows as system;

use std::error::Error;
use std::fmt;

/// The monitor's address on the wire, with the write bit.
const ADDRESS: u8 = 0x6E;

/// Source address, length, "set", LG's code, the value in two bytes, checksum.
type Packet = [u8; 7];

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Input {
    Hdmi1,
    Hdmi2,
}

impl Input {
    /// The only two packets that may ever be sent, both confirmed on the
    /// monitor. They are written out, not calculated, so that no mistake in the
    /// code can make a third one.
    const fn packet(self) -> Packet {
        match self {
            Input::Hdmi1 => [0x50, 0x84, 0x03, 0xF4, 0x00, 0x90, 0xDD],
            Input::Hdmi2 => [0x50, 0x84, 0x03, 0xF4, 0x00, 0x91, 0xDC],
        }
    }
}

impl fmt::Display for Input {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Input::Hdmi1 => "HDMI 1",
            Input::Hdmi2 => "HDMI 2",
        })
    }
}

/// Sends the packet for `input`, once. Success means that it was sent, not that
/// the monitor switched: in standby, for example, it ignores it.
pub fn switch_to(input: Input) -> Result<(), Box<dyn Error>> {
    system::send(input.packet())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// As they were confirmed on the monitor. A change here needs a new test on
    /// it first.
    #[test]
    fn packets_are_the_confirmed_ones() {
        assert_eq!(ADDRESS, 0x6E);
        assert_eq!(
            Input::Hdmi1.packet(),
            [0x50, 0x84, 0x03, 0xF4, 0x00, 0x90, 0xDD]
        );
        assert_eq!(
            Input::Hdmi2.packet(),
            [0x50, 0x84, 0x03, 0xF4, 0x00, 0x91, 0xDC]
        );
    }

    /// DDC/CI's checksum: the address and all bytes of the packet cancel out.
    #[test]
    fn checksums_are_right() {
        for input in [Input::Hdmi1, Input::Hdmi2] {
            let sum = input.packet().iter().fold(ADDRESS, |sum, byte| sum ^ byte);
            assert_eq!(sum, 0, "{input}");
        }
    }
}

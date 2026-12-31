//! Windows: one write to the LG through NVIDIA's driver. The monitor ignores
//! Windows' own way for DDC/CI.

mod nvapi;

use std::error::Error;

use self::nvapi::{Gpu, Nvapi};
use super::Packet;

pub fn send(packet: Packet) -> Result<(), Box<dyn Error>> {
    let nvapi = Nvapi::get()?;
    // Looked up each time, because the monitor may have been plugged in again.
    let (gpu, output) = find(nvapi)?;
    nvapi.write(gpu, output, packet)
}

/// The graphics chip and the output that the LG hangs on. Sends nothing.
fn find(nvapi: &Nvapi) -> Result<(Gpu, u32), Box<dyn Error>> {
    let mut connected = Vec::new();
    for gpu in nvapi.gpus()? {
        connected.push((gpu, nvapi.connected_outputs(gpu)?));
    }
    single(&connected)
}

/// The one output with a monitor, each being a bit in its chip's mask. The mask
/// doesn't say which monitor it is: with several there is no guessing, and a
/// single one is taken for the LG, the only one at this desk.
fn single<T: Copy>(connected: &[(T, u32)]) -> Result<(T, u32), Box<dyn Error>> {
    let count: u32 = connected.iter().map(|(_, mask)| mask.count_ones()).sum();
    match connected.iter().find(|(_, mask)| *mask != 0) {
        Some(found) if count == 1 => Ok(*found),
        Some(_) => Err(format!("{count} monitors on NVIDIA's chip, which one is the LG?").into()),
        None => Err("no monitor on NVIDIA's chip: it is off or not connected".into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_single_output_is_taken() {
        assert_eq!(single(&[('a', 0x1000)]).unwrap(), ('a', 0x1000));
        assert_eq!(single(&[('a', 0), ('b', 0x1000)]).unwrap(), ('b', 0x1000));

        assert!(single::<char>(&[]).is_err());
        assert!(single(&[('a', 0)]).is_err());
        // Two on one chip, and one on each of two.
        assert!(single(&[('a', 0x1100)]).is_err());
        assert!(single(&[('a', 0x1000), ('b', 0x0001)]).is_err());
    }

    /// Only where the LG is connected: `cargo test -- --ignored`.
    #[test]
    #[ignore = "needs the LG on an NVIDIA chip; sends nothing"]
    fn the_lg_is_found() {
        find(Nvapi::get().unwrap()).unwrap();
    }
}

//! macOS: one write to the LG over Apple's private IOAVService.
//!
//! The way to the monitor and the write are ported from m1ddc
//! (<https://github.com/waydabber/m1ddc>), commit
//! `04d949794102eb8df01ad3681afff6464a3eede2`, `sources/ioregistry.m` and
//! `sources/i2c.m`, under this licence:
//!
//! MIT License
//!
//! Copyright (c) 2021 waydabber
//!
//! Permission is hereby granted, free of charge, to any person obtaining a copy
//! of this software and associated documentation files (the "Software"), to deal
//! in the Software without restriction, including without limitation the rights
//! to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
//! copies of the Software, and to permit persons to whom the Software is
//! furnished to do so, subject to the following conditions:
//!
//! The above copyright notice and this permission notice shall be included in all
//! copies or substantial portions of the Software.
//!
//! THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
//! IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
//! FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
//! AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
//! LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
//! OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
//! SOFTWARE.

use std::error::Error;
use std::ffi::{CStr, c_char, c_void};
use std::ptr::NonNull;
use std::thread;
use std::time::Duration;

use objc2_core_foundation::{CFAllocator, CFRetained, CFString, CFType};
use objc2_io_kit::{
    IOIteratorIsValid, IOIteratorNext, IOObjectConformsTo, IOObjectRelease,
    IORegistryEntryCreateIterator, IORegistryEntryGetName, IORegistryEntrySearchCFProperty,
    IORegistryGetRootEntry, IOReturn, io_object_t, kIORegistryIterateRecursively, kIOReturnSuccess,
    kIOServicePlane,
};

use super::{ADDRESS, Packet};

/// How macOS names this model, from what the monitor says about itself. It holds
/// no serial number: the LG reports zeros there. The number that macOS gives a
/// display changes from time to time, so it can't be used.
const LG: &str = "1E6DF976-0000-0000-011A-010380502278";

/// m1ddc waits this long before each write.
const PAUSE: Duration = Duration::from_millis(10);

// IOKit has these two, but no header of Apple's declares them. The signatures
// are the ones m1ddc uses.
unsafe extern "C-unwind" {
    /// Returns a service that the caller owns, or null.
    fn IOAVServiceCreateWithService(
        allocator: Option<&CFAllocator>,
        service: io_object_t,
    ) -> Option<NonNull<CFType>>;

    /// Writes `data_address` and then `size` bytes of `data` to the chip.
    fn IOAVServiceWriteI2C(
        service: &CFType,
        chip_address: u32,
        data_address: u32,
        data: *mut c_void,
        size: u32,
    ) -> IOReturn;
}

pub fn send(packet: Packet) -> Result<(), Box<dyn Error>> {
    let service = find(LG)?;
    let [source, mut data @ ..] = packet;
    thread::sleep(PAUSE);
    // SAFETY: `service` is an IOAVService, because `find` returns nothing else.
    // `data` is a buffer of the given size, and is used only during the call.
    let result = unsafe {
        IOAVServiceWriteI2C(
            &service,
            // Without the write bit, which macOS adds itself.
            u32::from(ADDRESS >> 1),
            u32::from(source),
            data.as_mut_ptr().cast(),
            data.len() as u32,
        )
    };
    if result != kIOReturnSuccess {
        return Err(format!("macOS refused the write ({result:#010x})").into());
    }
    Ok(())
}

/// The IOAVService of the monitor that macOS calls `uuid`. Sends nothing.
///
/// In the registry, a display's external `DCPAVServiceProxy` comes after its
/// `IOMobileFramebuffer` and before that of the next display.
fn find(uuid: &str) -> Result<CFRetained<CFType>, Box<dyn Error>> {
    let mut seen = false;
    let mut ours = false;
    let mut objects = Objects::all()?;
    for object in &mut objects {
        if object.is_a(c"IOMobileFramebuffer") {
            ours = object.has("EDID UUID", uuid);
            seen |= ours;
        } else if ours
            && object.is_named(c"DCPAVServiceProxy")
            && object.has("Location", "External")
        {
            // SAFETY: the object is alive, and the default allocator may be left
            // out.
            let service = unsafe { IOAVServiceCreateWithService(None, object.0) };
            if let Some(service) = service {
                // SAFETY: a function with "Create" in its name hands its result
                // over to the caller, and nothing else here releases it.
                return Ok(unsafe { CFRetained::from_raw(service) });
            }
        }
    }
    // The walk also ends early when a device comes or goes meanwhile.
    if !IOIteratorIsValid(objects.0.0) {
        return Err("the Mac's devices changed during the search, try again".into());
    }
    Err(if seen {
        "the monitor is there, but macOS gives no way to write to it"
    } else {
        "the monitor wasn't found: it is off, asleep or not connected"
    }
    .into())
}

/// An object in macOS' registry of devices, released when dropped.
struct Object(io_object_t);

impl Drop for Object {
    fn drop(&mut self) {
        IOObjectRelease(self.0);
    }
}

impl Object {
    fn is_a(&self, class: &CStr) -> bool {
        // SAFETY: the text ends with a zero, and is only read up to there.
        unsafe { IOObjectConformsTo(self.0, text(class)) }
    }

    fn is_named(&self, wanted: &CStr) -> bool {
        let mut name: [c_char; 128] = [0; 128];
        // SAFETY: the buffer has the size that the function asks for.
        let result = unsafe { IORegistryEntryGetName(self.0, &mut name) };
        result == kIOReturnSuccess
            && wanted
                .to_bytes_with_nul()
                .iter()
                .zip(&name)
                .all(|(wanted, byte)| *wanted == *byte as u8)
    }

    /// Whether the first property `key`, here or further down, is `wanted`.
    fn has(&self, key: &'static str, wanted: &str) -> bool {
        // SAFETY: the plane is a text that ends with a zero, and is only read up
        // to there; the default allocator may be left out.
        let value = unsafe {
            IORegistryEntrySearchCFProperty(
                self.0,
                text(kIOServicePlane),
                Some(&CFString::from_static_str(key)),
                None,
                kIORegistryIterateRecursively,
            )
        };
        value
            .and_then(|value| value.downcast::<CFString>().ok())
            .is_some_and(|value| value.to_string() == wanted)
    }
}

/// Walks through every object, parents before their children.
struct Objects(Object);

impl Objects {
    fn all() -> Result<Self, Box<dyn Error>> {
        // Zero stands for the default way to reach IOKit.
        let root = Object(IORegistryGetRootEntry(0));
        let mut iterator = 0;
        // SAFETY: the plane is a text that ends with a zero, and is only read up
        // to there; `iterator` is there to be written to.
        let result = unsafe {
            IORegistryEntryCreateIterator(
                root.0,
                text(kIOServicePlane),
                kIORegistryIterateRecursively,
                &mut iterator,
            )
        };
        if result != kIOReturnSuccess {
            return Err(format!("macOS' registry can't be read ({result:#010x})").into());
        }
        Ok(Self(Object(iterator)))
    }
}

impl Iterator for Objects {
    type Item = Object;

    fn next(&mut self) -> Option<Object> {
        match IOIteratorNext(self.0.0) {
            0 => None,
            object => Some(Object(object)),
        }
    }
}

/// A text as IOKit's functions take it. They declare a buffer of 128 bytes that
/// may be changed, but only read it, up to its zero.
fn text(text: &CStr) -> *mut [c_char; 128] {
    text.as_ptr().cast_mut().cast()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Goes through the real registry, but finds nothing it could write to.
    #[test]
    fn an_unknown_monitor_is_not_found() {
        assert!(find("no-such-monitor").is_err());
    }

    /// Only where the LG is connected: `cargo test -- --ignored`.
    #[test]
    #[ignore = "needs the LG; sends nothing"]
    fn the_lg_is_found() {
        find(LG).unwrap();
    }
}

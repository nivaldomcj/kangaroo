// SPDX-FileCopyrightText: Copyright (c) 2019-2026 NVIDIA CORPORATION & AFFILIATES. All rights reserved.
// SPDX-License-Identifier: MIT
//
// Permission is hereby granted, free of charge, to any person obtaining a
// copy of this software and associated documentation files (the "Software"),
// to deal in the Software without restriction, including without limitation
// the rights to use, copy, modify, merge, publish, distribute, sublicense,
// and/or sell copies of the Software, and to permit persons to whom the
// Software is furnished to do so, subject to the following conditions:
//
// The above copyright notice and this permission notice shall be included in
// all copies or substantial portions of the Software.
//
// THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
// IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
// FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT.  IN NO EVENT SHALL
// THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
// LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING
// FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER
// DEALINGS IN THE SOFTWARE.

//! The part of NVIDIA's library that Kangaroo needs: find the outputs with a
//! monitor, and write to one.
//!
//! `nvapi64.dll` comes with the driver. It exports a single function, which
//! hands out all others by a number. The numbers, the signatures and the layout
//! of `NV_I2C_INFO_V3` come from `nvapi.h`, `nvapi_lite_common.h` and
//! `nvapi_interface.h` at <https://github.com/NVIDIA/nvapi>, commit
//! `70d337db9186e968eab622f7e786de7e437faf3d`, under the notice above.

use std::error::Error;
use std::ffi::{c_char, c_void};
use std::sync::OnceLock;
use std::{io, mem, ptr};

use windows_sys::Win32::System::LibraryLoader::{
    GetProcAddress, LOAD_LIBRARY_SEARCH_SYSTEM32, LoadLibraryExW,
};
use windows_sys::core::{s, w};

use crate::monitor::{ADDRESS, Packet};

/// `NvAPI_Status`: 0 is success, every failure is negative.
type Status = i32;

const MAX_GPUS: usize = 64;

/// The text for a status, which ends with a zero.
type Message = [c_char; 64];

/// `NvPhysicalGpuHandle`. Only `Nvapi::gpus` makes one, and it stays valid,
/// because the library is never unloaded.
#[derive(Clone, Copy)]
pub struct Gpu(*mut c_void);

/// `NV_I2C_INFO_V3`.
#[repr(C)]
struct I2cInfo {
    version: u32,
    display_mask: u32,
    is_ddc_port: u8,
    i2c_dev_address: u8,
    i2c_reg_address: *mut u8,
    reg_addr_size: u32,
    data: *mut u8,
    size: u32,
    i2c_speed: u32,
    i2c_speed_khz: u32,
    port_id: u8,
    is_port_id_set: u32,
}

/// `NV_I2C_INFO_VER3`: the size of the structure, and its version above that.
const I2C_INFO_VERSION: u32 = size_of::<I2cInfo>() as u32 | 3 << 16;
/// The field is out of use and has to hold this.
const I2C_SPEED_DEPRECATED: u32 = 0xFFFF;
/// Leaves the speed as it is.
const I2C_SPEED_DEFAULT: u32 = 0;

type QueryInterface = unsafe extern "C" fn(id: u32) -> *mut c_void;
type Initialize = unsafe extern "C" fn() -> Status;
type GetErrorMessage = unsafe extern "C" fn(Status, *mut Message) -> Status;
type EnumPhysicalGpus = unsafe extern "C" fn(*mut [*mut c_void; MAX_GPUS], *mut u32) -> Status;
type GetConnectedOutputs = unsafe extern "C" fn(*mut c_void, *mut u32) -> Status;
type I2cWrite = unsafe extern "C" fn(*mut c_void, *mut I2cInfo) -> Status;

/// NVIDIA's library, loaded and initialized.
pub struct Nvapi {
    get_error_message: GetErrorMessage,
    enum_physical_gpus: EnumPhysicalGpus,
    get_connected_outputs: GetConnectedOutputs,
    i2c_write: I2cWrite,
}

impl Nvapi {
    /// Loads the library the first time, and again only if that failed. It stays
    /// loaded until Kangaroo ends.
    pub fn get() -> Result<&'static Self, Box<dyn Error>> {
        static LOADED: OnceLock<Nvapi> = OnceLock::new();
        match LOADED.get() {
            Some(nvapi) => Ok(nvapi),
            None => {
                let nvapi = Self::load()?;
                Ok(LOADED.get_or_init(|| nvapi))
            }
        }
    }

    fn load() -> Result<Self, Box<dyn Error>> {
        // Only from System32, so that no other file of that name is taken.
        // SAFETY: the name ends with a zero, and the file handle has to be null.
        let library = unsafe {
            LoadLibraryExW(
                w!("nvapi64.dll"),
                ptr::null_mut(),
                LOAD_LIBRARY_SEARCH_SYSTEM32,
            )
        };
        if library.is_null() {
            let reason = io::Error::last_os_error();
            return Err(format!("NVIDIA's driver can't be loaded: {reason}").into());
        }
        // SAFETY: the library is loaded, and the name ends with a zero.
        let query = unsafe { GetProcAddress(library, s!("nvapi_QueryInterface")) }
            .ok_or("NVIDIA's driver has no nvapi_QueryInterface")?;
        // SAFETY: this is the signature of `nvapi_QueryInterface`; on 64-bit
        // Windows there is only one calling convention.
        let query = unsafe {
            mem::transmute::<unsafe extern "system" fn() -> isize, QueryInterface>(query)
        };

        // SAFETY: each number belongs to the function whose signature is the
        // type here, both as in NVIDIA's headers.
        let (initialize, nvapi) = unsafe {
            (
                function::<Initialize>(query, 0x0150_E828)?,
                Self {
                    get_error_message: function::<GetErrorMessage>(query, 0x6C2D_048C)?,
                    enum_physical_gpus: function::<EnumPhysicalGpus>(query, 0xE5AC_921F)?,
                    get_connected_outputs: function::<GetConnectedOutputs>(query, 0x1730_BFC9)?,
                    i2c_write: function::<I2cWrite>(query, 0xE812_EB07)?,
                },
            )
        };
        // SAFETY: it takes nothing, and may be called more than once.
        nvapi.check("NvAPI_Initialize", unsafe { initialize() })?;
        Ok(nvapi)
    }

    pub fn gpus(&self) -> Result<Vec<Gpu>, Box<dyn Error>> {
        let mut gpus = [ptr::null_mut(); MAX_GPUS];
        let mut count = 0;
        // SAFETY: the array has the length that the function asks for.
        let status = unsafe { (self.enum_physical_gpus)(&mut gpus, &mut count) };
        self.check("NvAPI_EnumPhysicalGPUs", status)?;
        Ok(gpus.into_iter().take(count as usize).map(Gpu).collect())
    }

    /// The outputs of `gpu` that have a monitor, one bit each.
    ///
    /// NVIDIA wants newer programs to use display IDs, but the write takes these
    /// bits.
    pub fn connected_outputs(&self, gpu: Gpu) -> Result<u32, Box<dyn Error>> {
        let mut mask = 0;
        // SAFETY: a `Gpu` is always valid, and `mask` is there to be written to.
        let status = unsafe { (self.get_connected_outputs)(gpu.0, &mut mask) };
        self.check("NvAPI_GPU_GetConnectedOutputs", status)?;
        Ok(mask)
    }

    /// Sends `packet` once to the monitor on `output`, a bit from
    /// `connected_outputs`.
    pub fn write(&self, gpu: Gpu, output: u32, packet: Packet) -> Result<(), Box<dyn Error>> {
        let [mut register, mut data @ ..] = packet;
        let mut info = i2c_info(output, &mut register, &mut data);
        // SAFETY: a `Gpu` is always valid. `info` points to `register` and
        // `data`, with their sizes, and both outlive the call.
        let status = unsafe { (self.i2c_write)(gpu.0, &mut info) };
        self.check("NvAPI_I2CWrite", status)
    }

    fn check(&self, call: &str, status: Status) -> Result<(), Box<dyn Error>> {
        if status == 0 {
            return Ok(());
        }
        let mut message: Message = [0; 64];
        // SAFETY: the buffer has the length that the function asks for. If it
        // fails, the buffer stays empty.
        unsafe { (self.get_error_message)(status, &mut message) };
        let message: String = message
            .iter()
            .take_while(|byte| **byte != 0)
            .map(|byte| char::from(*byte as u8))
            .collect();
        Err(format!("{call} failed: {message} ({status})").into())
    }
}

/// Asks NVIDIA's library for the function with this number.
///
/// # Safety
///
/// `F` has to be the type of a function pointer, with the signature of the
/// function that has the number `id`.
unsafe fn function<F>(query: QueryInterface, id: u32) -> Result<F, Box<dyn Error>> {
    const { assert!(size_of::<F>() == size_of::<*mut c_void>()) };
    // SAFETY: it takes any number, and returns null for one it doesn't know.
    let function = unsafe { query(id) };
    if function.is_null() {
        return Err(format!("NVIDIA's driver lacks the function {id:#010x}").into());
    }
    // SAFETY: it isn't null and has the right size, and the caller vouches for
    // the signature.
    Ok(unsafe { mem::transmute_copy::<*mut c_void, F>(&function) })
}

/// NVIDIA sends the register and then the data without a pause, so the monitor
/// gets the bytes of the packet in their order.
fn i2c_info(output: u32, register: &mut u8, data: &mut [u8]) -> I2cInfo {
    I2cInfo {
        version: I2C_INFO_VERSION,
        display_mask: output,
        is_ddc_port: 1,
        i2c_dev_address: ADDRESS,
        i2c_reg_address: register,
        reg_addr_size: 1,
        data: data.as_mut_ptr(),
        size: data.len() as u32,
        i2c_speed: I2C_SPEED_DEPRECATED,
        i2c_speed_khz: I2C_SPEED_DEFAULT,
        // No port is named, so it is the output's own, the one that was tried.
        port_id: 0,
        is_port_id_set: 0,
    }
}

#[cfg(test)]
mod tests {
    use std::mem::offset_of;

    use super::*;

    /// As in NVIDIA's headers for 64 bits.
    #[test]
    fn i2c_info_has_the_layout_of_the_headers() {
        assert_eq!(size_of::<I2cInfo>(), 64);
        assert_eq!(I2C_INFO_VERSION, 0x0003_0040);
        assert_eq!(offset_of!(I2cInfo, display_mask), 4);
        assert_eq!(offset_of!(I2cInfo, is_ddc_port), 8);
        assert_eq!(offset_of!(I2cInfo, i2c_dev_address), 9);
        assert_eq!(offset_of!(I2cInfo, i2c_reg_address), 16);
        assert_eq!(offset_of!(I2cInfo, reg_addr_size), 24);
        assert_eq!(offset_of!(I2cInfo, data), 32);
        assert_eq!(offset_of!(I2cInfo, size), 40);
        assert_eq!(offset_of!(I2cInfo, i2c_speed), 44);
        assert_eq!(offset_of!(I2cInfo, i2c_speed_khz), 48);
        assert_eq!(offset_of!(I2cInfo, port_id), 52);
        assert_eq!(offset_of!(I2cInfo, is_port_id_set), 56);
    }

    #[test]
    fn i2c_info_carries_the_register_and_the_data() {
        let (mut register, mut data) = (0x50, [1, 2, 3, 4, 5, 6]);
        let info = i2c_info(0x1000, &mut register, &mut data);
        assert_eq!(info.display_mask, 0x1000);
        assert_eq!((info.is_ddc_port, info.i2c_dev_address), (1, 0x6E));
        assert_eq!((info.reg_addr_size, info.size), (1, 6));
        assert_eq!((info.port_id, info.is_port_id_set), (0, 0));
        assert_eq!(info.i2c_reg_address, &raw mut register);
        assert_eq!(info.data, data.as_mut_ptr());
    }
}

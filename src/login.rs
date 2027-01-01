//! Whether Kangaroo starts when the user logs in. The system keeps that, not
//! Kangaroo, and the user can change it there as well.

#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "macos")]
pub use macos::{is_on, set};

#[cfg(windows)]
mod windows;
#[cfg(windows)]
pub use windows::{is_on, set};

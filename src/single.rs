//! Only one copy of Kangaroo runs: a second one would find the shortcuts taken
//! and put a second icon in the tray.

use std::fs::{File, TryLockError};
use std::path::Path;

/// The right to be the only copy, for as long as the file is kept. The system
/// takes it back when the program ends, also after a crash, so the file may stay
/// where it is.
pub fn only_copy(folder: &Path) -> Result<File, TryLockError> {
    let file = File::create(folder.join("running.lock")).map_err(TryLockError::Error)?;
    file.try_lock()?;
    Ok(file)
}

#[cfg(test)]
mod tests {
    use std::{env, fs, process};

    use super::*;

    #[test]
    fn a_second_copy_is_refused_until_the_first_ends() {
        let folder = env::temp_dir().join(format!("kangaroo-single-{}", process::id()));
        fs::create_dir_all(&folder).unwrap();
        let first = only_copy(&folder).unwrap();
        assert!(matches!(only_copy(&folder), Err(TryLockError::WouldBlock)));
        drop(first);
        only_copy(&folder).unwrap();
        fs::remove_dir_all(&folder).unwrap();
    }
}

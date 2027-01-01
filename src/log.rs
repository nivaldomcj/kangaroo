//! What Kangaroo did and what failed, in one small file. Started normally it has
//! no terminal, so without this nobody would see why something didn't work.

use std::fmt::Display;
use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::{env, panic};

use jiff::ZonedDateTime;

/// A full file becomes the old one, and the one before that is gone. This holds
/// some ten thousand lines.
const FULL: u64 = 1_000_000;

/// Writes `text` with the time, also to the terminal if there is one.
///
/// The file is opened for each line: there are few, and a second copy of
/// Kangaroo can write to it as well.
pub fn line(text: impl Display) {
    let line = format!(
        "{} {text}\n",
        ZonedDateTime::now().strftime("%Y-%m-%d %H:%M:%S")
    );
    // Nothing more can be done if these fail, and a panic would come back here.
    let _ = io::stderr().write_all(line.as_bytes());
    if let Err(error) = folder().and_then(|folder| append(&folder, &line)) {
        let _ = writeln!(io::stderr(), "the log can't be written, {error}");
    }
}

/// From now on a crash leaves its reason in the log.
pub fn crashes() {
    panic::set_hook(Box::new(|crash| line(format_args!("crashed: {crash}"))));
}

/// Kangaroo's own folder, where each system keeps such files. It is created if
/// it isn't there.
pub fn folder() -> io::Result<PathBuf> {
    #[cfg(target_os = "macos")]
    let folder = env::home_dir().map(|home| home.join("Library/Logs/Kangaroo"));
    #[cfg(not(target_os = "macos"))]
    let folder = env::var_os("LOCALAPPDATA").map(|data| Path::new(&data).join(r"Kangaroo\logs"));
    let folder = folder.ok_or_else(|| io::Error::other("the user has no folder for it"))?;
    fs::create_dir_all(&folder)?;
    Ok(folder)
}

fn append(folder: &Path, line: &str) -> io::Result<()> {
    let path = folder.join("kangaroo.log");
    let mut note = String::new();
    if fs::metadata(&path).is_ok_and(|file| file.len() >= FULL) {
        // It fails while another program has the file open on Windows. A log
        // that grows is better than lost lines, and the next line tries again.
        if let Err(error) = fs::rename(&path, folder.join("kangaroo.old.log")) {
            note = format!("the full log can't be replaced, {error}\n");
        }
    }
    let mut file: File = OpenOptions::new().create(true).append(true).open(&path)?;
    file.write_all((note + line).as_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_full_file_is_replaced() {
        let folder = env::temp_dir().join(format!("kangaroo-log-{}", std::process::id()));
        fs::create_dir_all(&folder).unwrap();
        let read = |name: &str| fs::read_to_string(folder.join(name)).unwrap();

        append(&folder, "one\n").unwrap();
        append(&folder, "two\n").unwrap();
        assert_eq!(read("kangaroo.log"), "one\ntwo\n");

        let full = "x".repeat(FULL as usize);
        append(&folder, &full).unwrap();
        append(&folder, "three\n").unwrap();
        assert_eq!(read("kangaroo.log"), "three\n");
        assert_eq!(read("kangaroo.old.log"), format!("one\ntwo\n{full}"));

        // The second time there is an old one already.
        append(&folder, &full).unwrap();
        append(&folder, "four\n").unwrap();
        assert_eq!(read("kangaroo.log"), "four\n");
        assert_eq!(read("kangaroo.old.log"), format!("three\n{full}"));

        // If it can't be replaced, the lines still arrive.
        fs::remove_file(folder.join("kangaroo.old.log")).unwrap();
        fs::create_dir_all(folder.join("kangaroo.old.log/in the way")).unwrap();
        append(&folder, &full).unwrap();
        append(&folder, "five\n").unwrap();
        let log = read("kangaroo.log");
        assert!(log.starts_with("four\n") && log.ends_with("\nfive\n"));
        assert!(log.contains("the full log can't be replaced"));
        fs::remove_dir_all(&folder).unwrap();
    }
}

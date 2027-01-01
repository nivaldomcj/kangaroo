//! Windows: the user's startup programs in the registry. No admin rights are
//! needed for them.

use std::env;
use std::error::Error;

use windows_registry::{CURRENT_USER, Key, Result as RegistryResult};

const NAME: &str = "Kangaroo";
/// Holds what to start.
const STARTED: &str = "Run";
/// Holds what the user switched off in the task manager or the settings.
const SWITCHED_OFF: &str = r"Explorer\StartupApproved\Run";

pub fn is_on() -> Result<bool, Box<dyn Error>> {
    Ok(is_on_in(&startup()?, &command()?)?)
}

pub fn set(on: bool) -> Result<(), Box<dyn Error>> {
    let command = command()?;
    Ok(set_in(&startup()?, on.then_some(&command))?)
}

/// What starts the program that runs now, so it should be the installed one. In
/// quotes, because the folder may have a space in its name.
fn command() -> Result<String, Box<dyn Error>> {
    let program = env::current_exe()?;
    let program = program
        .to_str()
        .ok_or("its folder has an unreadable name")?;
    Ok(format!("\"{program}\""))
}

fn startup() -> RegistryResult<Key> {
    CURRENT_USER.create(r"Software\Microsoft\Windows\CurrentVersion")
}

/// Off as well if the entry starts another copy, such as one from an older
/// folder. Ticking the box then puts this one in its place.
fn is_on_in(startup: &Key, command: &str) -> RegistryResult<bool> {
    if found(startup.create(STARTED)?.get_string(NAME))?.as_deref() != Some(command) {
        return Ok(false);
    }
    // An odd first byte means switched off. Without a value it is on.
    let switch = found(startup.create(SWITCHED_OFF)?.get_value(NAME))?;
    Ok(switch.is_none_or(|value| value.first().is_none_or(|byte| byte % 2 == 0)))
}

/// Has `command` started from now on, or nothing. A switch from before is taken
/// away: the user has just decided anew.
fn set_in(startup: &Key, command: Option<&str>) -> RegistryResult<()> {
    let started = startup.create(STARTED)?;
    match command {
        Some(command) => started.set_string(NAME, command)?,
        None => {
            found(started.remove_value(NAME))?;
        }
    }
    found(startup.create(SWITCHED_OFF)?.remove_value(NAME))?;
    Ok(())
}

/// A value that isn't there is no failure.
fn found<T>(result: RegistryResult<T>) -> RegistryResult<Option<T>> {
    const FILE_NOT_FOUND: u32 = 0x8007_0002;
    match result {
        Ok(value) => Ok(Some(value)),
        Err(error) if error.code().0 as u32 == FILE_NOT_FOUND => Ok(None),
        Err(error) => Err(error),
    }
}

#[cfg(test)]
mod tests {
    use windows_registry::Type;

    use super::*;

    /// In a key of its own, so that nothing starts because of a test.
    #[test]
    fn the_entry_follows_the_user() {
        const COMMAND: &str = "\"kangaroo.exe\"";
        let path = format!(r"Software\Kangaroo test {}", std::process::id());
        let startup = CURRENT_USER.create(&path).unwrap();
        let on = || is_on_in(&startup, COMMAND).unwrap();
        let switch = |byte| {
            let key = startup.create(SWITCHED_OFF).unwrap();
            let value = [byte, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
            key.set_bytes(NAME, Type::Bytes, &value).unwrap();
        };

        assert!(!on());
        set_in(&startup, Some("\"old.exe\"")).unwrap();
        assert!(!on());
        set_in(&startup, Some(COMMAND)).unwrap();
        assert!(on());
        switch(3);
        assert!(!on());
        switch(2);
        assert!(on());
        // Switched off there, then ticked again here.
        switch(3);
        set_in(&startup, Some(COMMAND)).unwrap();
        assert!(on());
        set_in(&startup, None).unwrap();
        assert!(!on());
        // Already off is fine too.
        set_in(&startup, None).unwrap();
        CURRENT_USER.remove_tree(&path).unwrap();
    }
}

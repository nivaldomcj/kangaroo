//! macOS: the login items in the system settings. macOS enters the app that
//! asks, so it has to be the installed one.

use std::error::Error;

use objc2_service_management::{SMAppService, SMAppServiceStatus};

pub fn is_on() -> Result<bool, Box<dyn Error>> {
    // SAFETY: both only ask, and take nothing that could be wrong.
    let status = unsafe { SMAppService::mainAppService().status() };
    // Among the others is "not found", which is no failure: macOS says it of
    // every app that was never entered.
    Ok(status == SMAppServiceStatus::Enabled)
}

pub fn set(on: bool) -> Result<(), Box<dyn Error>> {
    // SAFETY: as above; the errors come back as objects that are owned here.
    let result = unsafe {
        let app = SMAppService::mainAppService();
        if on {
            app.registerAndReturnError()
        } else {
            app.unregisterAndReturnError()
        }
    };
    result.map_err(|error| error.localizedDescription().to_string().into())
}

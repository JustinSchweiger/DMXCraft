//! The one hidapi context of the program. hidapi is not thread-safe for
//! enumerating and opening (on macOS all threads share one `IOHIDManager`;
//! concurrent use crashes the process), so every call goes through this lock.

use std::sync::{Mutex, MutexGuard};

static HID: Mutex<Option<hidapi::HidApi>> = Mutex::new(None);

/// Runs `f` with the hidapi context, its device list refreshed to these
/// (vendor, product) IDs (product 0 = all of the vendor).
pub(crate) fn with<R>(
    ids: &[(u16, u16)],
    f: impl FnOnce(&hidapi::HidApi) -> R,
) -> Result<R, String> {
    let mut guard = lock();
    let api = match guard.as_mut() {
        Some(api) => api,
        None => guard.insert(hidapi::HidApi::new().map_err(|e| e.to_string())?),
    };
    api.reset_devices().map_err(|e| e.to_string())?;
    for (vendor, product) in ids {
        api.add_devices(*vendor, *product)
            .map_err(|e| e.to_string())?;
    }
    Ok(f(api))
}

/// Hold this while closing a device: closing also talks to the shared HID
/// state.
pub(crate) fn lock() -> MutexGuard<'static, Option<hidapi::HidApi>> {
    HID.lock().unwrap_or_else(|p| p.into_inner())
}

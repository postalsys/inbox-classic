//! The check for a new version through C (pe-core `updates.rs`): the Windows app installed by its installer asks once
//! a day and on Help > Check for Updates; the Mac has Sparkle, Linux its package managers.

use std::ffi::c_char;
use std::ptr::null_mut;

use pe_core::updates::{UpdateState, release_page};

use crate::core::{PeCore, arg, with};
use crate::into_c_string;

#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PeUpdateState {
    /// No such check, or it is still running
    Unknown = 0,
    /// This is the newest version
    Current = 1,
    /// A newer version is out
    Available = 2,
    /// The check got no answer
    Failed = 3,
}

/// What a check found
#[repr(C)]
pub struct PeUpdateCheck {
    pub state: PeUpdateState,
    /// Whether the app says so: always after Help > Check for Updates, once per new version after a check by itself
    pub tell: bool,
    /// UTF-8, the newest version for `Current` and `Available`, NULL otherwise: free with `pe_string_free`
    pub version: *mut c_char,
    /// UTF-8, the page of the newer version's release for `Available`, NULL otherwise: free with `pe_string_free`
    pub page: *mut c_char,
}

/// Whether the app checks for a new version by itself (Options' Check for updates automatically)
///
/// # Safety
/// `core` must be a live handle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_checks_for_updates(core: *const PeCore) -> bool {
    // SAFETY: as the caller guarantees
    unsafe { with(core, false, |core| core.checks_for_updates().unwrap_or(false)) }
}

/// # Safety
/// `core` must be a live handle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_set_checks_for_updates(core: *const PeCore, on: bool) -> bool {
    // SAFETY: as the caller guarantees
    unsafe { with(core, false, |core| core.set_checks_for_updates(on).is_ok()) }
}

/// Asks for the latest release in the background: `UpdateChecked` follows with the request this returns, for
/// `pe_update_check_result`. `asked` for Help > Check for Updates; otherwise the check runs only while the setting is
/// on and a day after the one before, and 0 says it was not due.
///
/// # Safety
/// `core` must be a live handle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_update_check_start(core: *const PeCore, asked: bool) -> u64 {
    // SAFETY: as the caller guarantees
    unsafe {
        with(core, 0, |core| {
            core.update_check_start(asked).ok().flatten().unwrap_or(0)
        })
    }
}

/// What the check `request` found, once (at `UpdateChecked`); `Unknown` while it runs or for no such check
///
/// # Safety
/// `core` must be a live handle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_update_check_result(core: *const PeCore, request: u64) -> PeUpdateCheck {
    let unknown = || PeUpdateCheck {
        state: PeUpdateState::Unknown,
        tell: false,
        version: null_mut(),
        page: null_mut(),
    };
    // SAFETY: as the caller guarantees
    unsafe {
        with(core, unknown(), |core| match core.update_check_result(request) {
            None => unknown(),
            Some(found) => {
                let state = match found.state {
                    UpdateState::Current => PeUpdateState::Current,
                    UpdateState::Available => PeUpdateState::Available,
                    UpdateState::Failed => PeUpdateState::Failed,
                };
                let page = match state {
                    PeUpdateState::Available => into_c_string(release_page(&found.version)),
                    _ => null_mut(),
                };
                let version = if found.version.is_empty() {
                    null_mut()
                } else {
                    into_c_string(found.version)
                };
                PeUpdateCheck {
                    state,
                    tell: found.tell,
                    version,
                    page,
                }
            }
        })
    }
}

/// Checks ask `url` (`http://` too) in place of GitHub: the UI test's `--update-server`, with `--test-hooks` only
///
/// # Safety
/// `core` must be a live handle, `url` a NUL-terminated string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pe_core_use_test_update_server(core: *const PeCore, url: *const c_char) {
    // SAFETY: as the caller guarantees
    let Some(url) = (unsafe { arg(url) }) else {
        return;
    };
    // SAFETY: as the caller guarantees
    unsafe { with(core, (), |core| core.set_updates_url(url)) }
}

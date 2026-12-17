//! What the Windows app's check for a new version keeps between runs (pe-core `updates.rs`): whether it checks by
//! itself, when it last asked, and the newest version it told the user of.

use crate::{Result, Store};

const CHECK: &str = "updates.check";
const CHECKED_AT: &str = "updates.checked_at";
const TOLD: &str = "updates.told";

impl Store {
    /// Whether the app checks for a new version by itself (on until the user turns it off)
    pub fn checks_for_updates(&self) -> Result<bool> {
        self.bool_setting(CHECK, true)
    }

    pub fn set_checks_for_updates(&self, on: bool) -> Result<()> {
        self.set_bool_setting(CHECK, on)
    }

    /// When the last check began, in seconds since 1970; None before the first
    pub fn updates_checked_at(&self) -> Result<Option<u64>> {
        Ok(self.text_setting(CHECKED_AT)?.and_then(|value| value.parse().ok()))
    }

    pub fn set_updates_checked_at(&self, seconds: u64) -> Result<()> {
        self.set_text_setting(CHECKED_AT, &seconds.to_string())
    }

    /// The newest version a check by itself told the user of; None before the first
    pub fn update_told(&self) -> Result<Option<String>> {
        self.text_setting(TOLD)
    }

    pub fn set_update_told(&self, version: &str) -> Result<()> {
        self.set_text_setting(TOLD, version)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checking_is_on_until_turned_off_and_the_rest_is_kept() {
        let store = Store::open_in_memory().unwrap();
        assert!(store.checks_for_updates().unwrap());
        assert_eq!(store.updates_checked_at().unwrap(), None);
        assert_eq!(store.update_told().unwrap(), None);
        store.set_checks_for_updates(false).unwrap();
        store.set_updates_checked_at(1_800_000_000).unwrap();
        store.set_update_told("1.2.3").unwrap();
        assert!(!store.checks_for_updates().unwrap());
        assert_eq!(store.updates_checked_at().unwrap(), Some(1_800_000_000));
        assert_eq!(store.update_told().unwrap().as_deref(), Some("1.2.3"));
    }
}

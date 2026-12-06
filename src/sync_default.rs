//! Port of `SyncDefault.swift`: Sync with iCloud and Handoff are on for a
//! new install, never turned on by an update for an install from before.

use std::collections::HashMap;

pub const KEY: &str = "icloud.default";
pub const NEW: &str = "new";
pub const EXISTING: &str = "existing";

/// Lines only a Search that has run before leaves.
pub const TRACES: &[&str] = &[
    "welcomed",
    "glyph",
    "passkeys.for",
    "passkeys.entitled",
    "NSWindow Frame search",
    "icloud",
    "handoff",
];

/// One time only: a Search folder (`ran_before`) or any trace means an
/// install from before.
pub fn settle(store: &mut HashMap<String, String>, ran_before: bool) {
    if store.contains_key(KEY) {
        return;
    }
    let before = ran_before || TRACES.iter().any(|t| store.contains_key(*t));
    store.insert(KEY.into(), if before { EXISTING } else { NEW }.into());
}

pub fn is_new(store: &HashMap<String, String>) -> bool {
    store.get(KEY).map(String::as_str) == Some(NEW)
}

/// Where the welcome's two switches start: on for a new install that hasn't
/// been through the welcome yet; otherwise as they are.
pub fn starts(new: bool, welcomed: bool, sync_on: bool, handoff_on: bool) -> (bool, bool) {
    if new && !welcomed {
        (true, true)
    } else {
        (sync_on, handoff_on)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_run_on_a_clean_store_is_new() {
        let mut store = HashMap::new();
        settle(&mut store, false);
        assert!(is_new(&store));
        assert_eq!(store[KEY], NEW);
    }

    #[test]
    fn a_trace_means_existing() {
        let mut store = HashMap::new();
        store.insert("welcomed".into(), "1".into());
        settle(&mut store, false);
        assert!(!is_new(&store));
    }

    #[test]
    fn a_search_folder_means_existing() {
        let mut store = HashMap::new();
        settle(&mut store, true);
        assert!(!is_new(&store));
    }

    #[test]
    fn settled_once_and_kept() {
        let mut store = HashMap::new();
        settle(&mut store, false);
        store.insert("welcomed".into(), "1".into());
        settle(&mut store, false);
        assert!(is_new(&store));
    }

    #[test]
    fn switches_start_on_only_for_a_new_unwelcomed_install() {
        assert_eq!(starts(true, false, false, false), (true, true));
        assert_eq!(starts(true, true, false, true), (false, true));
        assert_eq!(starts(false, false, false, false), (false, false));
    }
}

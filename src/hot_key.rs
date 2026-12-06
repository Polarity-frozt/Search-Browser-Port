//! Port of the portable logic in `HotKey.swift`: a key that reaches the app
//! from whichever app is in front.
//!
//! Carbon's hot key registration is macOS-only; the modifier mapping and
//! the "is this one of the system's own keys" rule are ported.

/// Carbon's modifier flags.
pub const CMD_KEY: u32 = 0x100;
pub const SHIFT_KEY: u32 = 0x200;
pub const OPTION_KEY: u32 = 0x800;
pub const CONTROL_KEY: u32 = 0x1000;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct KeyCombo {
    pub command: bool,
    pub shift: bool,
    pub option: bool,
    pub control: bool,
}

/// Carbon's modifier flags for a key Settings recorded.
pub fn modifiers(combo: KeyCombo) -> u32 {
    let mut flags = 0;
    if combo.command {
        flags |= CMD_KEY;
    }
    if combo.shift {
        flags |= SHIFT_KEY;
    }
    if combo.option {
        flags |= OPTION_KEY;
    }
    if combo.control {
        flags |= CONTROL_KEY;
    }
    flags
}

/// One of macOS's own symbolic hot keys, as `CopySymbolicHotKeys` gives it.
#[derive(Debug, Clone, Copy)]
pub struct SymbolicHotKey {
    pub enabled: bool,
    pub code: u16,
    pub modifiers: u32,
}

/// Whether the system already keeps this key: its arrows and function keys
/// carry fn as well, which a recorded key never does, so they are compared
/// without it.
pub fn used_by_macos(code: u16, modifiers: u32, entries: &[SymbolicHotKey]) -> bool {
    let held = CMD_KEY | SHIFT_KEY | OPTION_KEY | CONTROL_KEY;
    entries.iter().any(|entry| {
        entry.enabled && entry.code == code && entry.modifiers & held == modifiers & held
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn modifiers_map_each_flag() {
        assert_eq!(modifiers(KeyCombo::default()), 0);
        assert_eq!(modifiers(KeyCombo { command: true, ..Default::default() }), CMD_KEY);
        assert_eq!(
            modifiers(KeyCombo { command: true, shift: true, option: true, control: true }),
            CMD_KEY | SHIFT_KEY | OPTION_KEY | CONTROL_KEY
        );
    }

    #[test]
    fn a_system_key_is_recognised_without_fn() {
        let entries = [SymbolicHotKey { enabled: true, code: 20, modifiers: SHIFT_KEY | OPTION_KEY | 0x800000 }];
        assert!(used_by_macos(20, SHIFT_KEY | OPTION_KEY, &entries));
        assert!(!used_by_macos(20, SHIFT_KEY, &entries));
        assert!(!used_by_macos(21, SHIFT_KEY | OPTION_KEY, &entries));
    }

    #[test]
    fn disabled_entries_do_not_count() {
        let entries = [SymbolicHotKey { enabled: false, code: 20, modifiers: 0 }];
        assert!(!used_by_macos(20, 0, &entries));
    }
}

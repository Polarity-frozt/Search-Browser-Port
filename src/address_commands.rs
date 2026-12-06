//! Port of the matching in `AddressCommands.swift`: the address field as a
//! command line. Only the whole word runs on Return; part of a word is only
//! offered.

use crate::fuzzy;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AddressCommand {
    Settings,
    NewTab,
    NewPrivateTab,
    NewSpace,
    Bookmarks,
    History,
    Downloads,
    Passwords,
    ToggleSidebar,
}

impl AddressCommand {
    pub const ALL: [AddressCommand; 9] = [
        AddressCommand::Settings,
        AddressCommand::NewTab,
        AddressCommand::NewPrivateTab,
        AddressCommand::NewSpace,
        AddressCommand::Bookmarks,
        AddressCommand::History,
        AddressCommand::Downloads,
        AddressCommand::Passwords,
        AddressCommand::ToggleSidebar,
    ];

    /// What you'd type to reach it.
    pub fn aliases(&self) -> &'static [&'static str] {
        match self {
            AddressCommand::Settings => &["settings", "preferences"],
            AddressCommand::NewTab => &["new tab"],
            AddressCommand::NewPrivateTab => &["new private tab", "private tab"],
            AddressCommand::NewSpace => &["new space"],
            AddressCommand::Bookmarks => &["bookmarks"],
            AddressCommand::History => &["history"],
            AddressCommand::Downloads => &["downloads"],
            AddressCommand::Passwords => &["passwords"],
            AddressCommand::ToggleSidebar => &["toggle sidebar", "sidebar"],
        }
    }
}

/// The command whose words are all that was typed. Only the whole thing: a
/// command must not take a search from anyone, so "settings for gmail" or
/// "sett" still searches.
pub fn matching(typed: &str, available: impl Fn(AddressCommand) -> bool) -> Option<AddressCommand> {
    let needle = typed.trim().to_lowercase();
    AddressCommand::ALL
        .into_iter()
        .find(|c| available(*c) && c.aliases().contains(&needle.as_str()))
}

/// A command that partly matches: "down", "dwn" or "downlaods" for
/// Downloads. From three letters, and only offered, never run on Return.
/// Closest first: a prefix, then an abbreviation, then a typo.
pub fn near(typed: &str, available: impl Fn(AddressCommand) -> bool) -> Option<AddressCommand> {
    let needle = typed.trim().to_lowercase();
    if needle.chars().count() < 3 || matching(&needle, &available).is_some() {
        return None;
    }
    let letters = needle.as_bytes().to_vec();
    let pool: Vec<AddressCommand> = AddressCommand::ALL.into_iter().filter(|c| available(*c)).collect();
    let tests: [&dyn Fn(&str) -> bool; 3] = [
        &|alias| alias.starts_with(&needle) || alias.split(' ').any(|w| w.starts_with(&needle)),
        &|alias| alias.split(' ').any(|w| fuzzy::abbreviates(&needle, w)),
        &|alias| fuzzy::nearly(&letters, alias.as_bytes()),
    ];
    for test in tests {
        if let Some(found) = pool.iter().find(|c| c.aliases().iter().any(|alias| test(alias))) {
            return Some(*found);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_whole_word_matches() {
        assert_eq!(matching("settings", |_| true), Some(AddressCommand::Settings));
        assert_eq!(matching("  History ", |_| true), Some(AddressCommand::History));
        assert_eq!(matching("settings for gmail", |_| true), None);
        assert_eq!(matching("sett", |_| true), None);
    }

    #[test]
    fn unavailable_commands_are_passed_over() {
        assert_eq!(matching("new space", |c| c != AddressCommand::NewSpace), None);
    }

    #[test]
    fn near_finds_prefix_abbreviation_and_typo() {
        assert_eq!(near("down", |_| true), Some(AddressCommand::Downloads));
        assert_eq!(near("dwn", |_| true), Some(AddressCommand::Downloads));
        assert_eq!(near("downlaods", |_| true), Some(AddressCommand::Downloads));
    }

    #[test]
    fn near_is_quiet_for_short_or_exact_or_unknown() {
        assert_eq!(near("do", |_| true), None);
        assert_eq!(near("downloads", |_| true), None);
        assert_eq!(near("xyzzy", |_| true), None);
    }
}

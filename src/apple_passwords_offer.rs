//! Port of `ApplePasswordsOffer.swift`: "Use your Apple passwords?" - one
//! quiet row under a sign-in box, offered sparingly and remembered.
//!
//! The macOS helper and Passwords app are stubs; the offer rules are the
//! original's.

use std::collections::BTreeSet;

/// Gone unanswered this many times, and it isn't offered again.
pub const PATIENCE: u32 = 2;

/// Where the answers are kept.
#[derive(Debug, Default)]
pub struct OfferStore {
    pub offered: BTreeSet<String>,
    pub unanswered: u32,
    pub never: bool,
}

/// What the decision is made from, gathered for the box the caret is in.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Field {
    /// The page's address is an ordinary (not private) one.
    pub page: bool,
    pub private_tab: bool,
    /// The host of the frame the box is in, when it isn't the page itself.
    pub frame_host: Option<String>,
    /// A box that goes with a password.
    pub passwords: bool,
    /// How many accounts the app keeps for the site.
    pub kept: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Settings {
    /// Apple Passwords already on: nothing to offer.
    pub apple_on: bool,
    /// Filling turned off: the list of accounts doesn't come up at all.
    pub fills: bool,
    pub helper: bool,
    pub test_run: bool,
    pub bench_asks: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Settings { apple_on: false, fills: true, helper: true, test_run: false, bench_asks: false }
    }
}

/// The site the offer is counted against, if it may be offered under this
/// box. None: not here, not now. `offers_on` is ApplePasswords.offers(on:
/// privateTab:), the host it may offer on; `registrable` is Vault.registrable.
pub fn site(
    field: &Field,
    settings: &Settings,
    store: &OfferStore,
    offers_on: impl Fn(bool, bool) -> Option<String>,
    registrable: impl Fn(&str) -> String,
) -> Option<String> {
    if settings.apple_on || !settings.fills || !settings.helper || (settings.test_run && !settings.bench_asks) {
        return None;
    }
    if !field.passwords || field.kept != 0 {
        return None;
    }
    let host = offers_on(field.page, field.private_tab)?;
    let site = registrable(&host);
    if let Some(frame) = field.frame_host.as_deref().map(str::to_lowercase) {
        if registrable(&frame) != site {
            return None;
        }
    }
    if store.never || store.unanswered >= PATIENCE || store.offered.contains(&site) {
        return None;
    }
    Some(site)
}

impl OfferStore {
    /// It came up under a box on this site: not again here.
    pub fn shown(&mut self, site: &str) {
        self.offered.insert(site.to_string());
    }

    /// It went without an answer: the caret left, or another list came up.
    pub fn unanswered(&mut self) {
        self.unanswered += 1;
    }

    /// Its cross: never again, anywhere.
    pub fn dismissed(&mut self) {
        self.never = true;
    }

    /// Whether it will ever come up again.
    pub fn retired(&self) -> bool {
        self.never || self.unanswered >= PATIENCE
    }

    /// Back to never offered, for a test.
    pub fn forget(&mut self) {
        *self = OfferStore::default();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn reg(host: &str) -> String {
        host.split('.').rev().take(2).collect::<Vec<_>>().into_iter().rev().collect::<Vec<_>>().join(".")
    }

    fn offers(page: bool, private: bool) -> Option<String> {
        if page && !private {
            Some("login.example.com".into())
        } else {
            None
        }
    }

    fn field() -> Field {
        Field { page: true, private_tab: false, frame_host: None, passwords: true, kept: 0 }
    }

    #[test]
    fn an_ordinary_box_on_a_plain_page_gets_it() {
        let store = OfferStore::default();
        assert_eq!(site(&field(), &Settings::default(), &store, offers, reg), Some("example.com".into()));
    }

    #[test]
    fn all_the_switches_hold_it_back() {
        let store = OfferStore::default();
        for settings in [
            Settings { apple_on: true, ..Default::default() },
            Settings { fills: false, ..Default::default() },
            Settings { helper: false, ..Default::default() },
            Settings { test_run: true, ..Default::default() },
        ] {
            assert_eq!(site(&field(), &settings, &store, offers, reg), None);
        }
        let bench = Settings { test_run: true, bench_asks: true, ..Default::default() };
        assert!(site(&field(), &bench, &store, offers, reg).is_some());
    }

    #[test]
    fn the_box_and_the_site_matter() {
        let store = OfferStore::default();
        assert_eq!(site(&Field { passwords: false, ..field() }, &Settings::default(), &store, offers, reg), None);
        assert_eq!(site(&Field { kept: 1, ..field() }, &Settings::default(), &store, offers, reg), None);
        assert_eq!(site(&Field { private_tab: true, ..field() }, &Settings::default(), &store, offers, reg), None);
        assert_eq!(site(&Field { frame_host: Some("other.com".into()), ..field() }, &Settings::default(), &store, offers, reg), None);
        assert!(site(&Field { frame_host: Some("ads.example.com".into()), ..field() }, &Settings::default(), &store, offers, reg).is_some());
    }

    #[test]
    fn it_is_offered_once_a_site_and_then_retired() {
        let mut store = OfferStore::default();
        store.shown("example.com");
        assert_eq!(site(&field(), &Settings::default(), &store, offers, reg), None);

        // Another site is still offered, until two unanswered offers in all.
        let mut store = OfferStore::default();
        store.unanswered();
        assert_eq!(site(&field(), &Settings::default(), &store, offers, reg), Some("example.com".into()));
        store.unanswered();
        assert!(store.retired());
        assert_eq!(site(&field(), &Settings::default(), &store, offers, reg), None);

        store.dismissed();
        assert!(store.retired());
    }
}

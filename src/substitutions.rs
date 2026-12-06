//! Port of `Substitution.swift`: text substitutions inside pages.
//!
//! The Swift file reads and toggles WebKit's own text-checker switches
//! (`NSSpellChecker`, `UserDefaults`, `NSMenuItem` validation). There is no
//! Rust or Windows counterpart for those calls, so the data model is ported
//! faithfully and the platform layer is a documented stub: WebView2 does not
//! expose smart-quote/dash/text-replacement toggles through wry.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Substitution {
    Quotes,
    Dashes,
    Replacement,
}

impl Substitution {
    pub const ALL: &'static [Substitution] =
        &[Substitution::Quotes, Substitution::Dashes, Substitution::Replacement];

    pub fn title(&self) -> &'static str {
        match self {
            Substitution::Quotes => "Smart Quotes",
            Substitution::Dashes => "Smart Dashes",
            Substitution::Replacement => "Text Replacement",
        }
    }

    /// Where WebKit keeps it (the original's defaults keys).
    pub fn key(&self) -> &'static str {
        match self {
            Substitution::Quotes => "WebAutomaticQuoteSubstitutionEnabled",
            Substitution::Dashes => "WebAutomaticDashSubstitutionEnabled",
            Substitution::Replacement => "WebAutomaticTextReplacementEnabled",
        }
    }

    /// Where each starts when nothing was chosen: text replacement as the
    /// system has it, smart quotes and dashes off.
    pub fn start(&self, system_replacement: bool) -> bool {
        match self {
            Substitution::Replacement => system_replacement,
            _ => false,
        }
    }

    /// Whether it is on in pages.
    ///
    /// macOS asks WebKit through the web view's menu-item validation; on
    /// Windows WebView2 exposes no such switch through wry, so the stored
    /// choice is the answer.
    pub fn is_on(&self, stored: bool) -> bool {
        stored
    }

    /// Flipped for every page.
    ///
    /// macOS performs WebKit's own selector; on Windows there is nothing to
    /// perform it on, so the caller stores the new choice instead.
    pub fn toggled(&self, stored: bool) -> bool {
        !self.is_on(stored)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn titles_and_keys_match_the_original() {
        assert_eq!(Substitution::Quotes.title(), "Smart Quotes");
        assert_eq!(Substitution::Quotes.key(), "WebAutomaticQuoteSubstitutionEnabled");
        assert_eq!(Substitution::Dashes.key(), "WebAutomaticDashSubstitutionEnabled");
        assert_eq!(Substitution::Replacement.key(), "WebAutomaticTextReplacementEnabled");
    }

    #[test]
    fn starts_follow_the_mac_rule() {
        assert!(!Substitution::Quotes.start(true));
        assert!(!Substitution::Dashes.start(true));
        assert!(Substitution::Replacement.start(true));
        assert!(!Substitution::Replacement.start(false));
    }

    #[test]
    fn toggling_flips_the_stored_choice() {
        assert_eq!(Substitution::Quotes.toggled(false), true);
        assert_eq!(Substitution::Quotes.toggled(true), false);
    }
}

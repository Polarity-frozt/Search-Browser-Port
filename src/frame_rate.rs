//! Port of the `FastPages` rule in `FrameRate.swift`: pages at 120 Hz, on a
//! screen that can go that fast. The WebKit feature flag is a stub.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FastPages {
    Never,
    OnPower,
    Always,
}

impl FastPages {
    pub const ALL: [FastPages; 3] = [FastPages::Never, FastPages::OnPower, FastPages::Always];

    pub fn title(&self) -> &'static str {
        match self {
            FastPages::Never => "Never",
            FastPages::OnPower => "On power",
            FastPages::Always => "Always",
        }
    }
}

/// Whether pages are drawn past 60 right now.
pub fn fast(mode: FastPages, on_power: bool) -> bool {
    mode == FastPages::Always || (mode == FastPages::OnPower && on_power)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_chosen_modes_go_fast() {
        assert!(!fast(FastPages::Never, true));
        assert!(fast(FastPages::OnPower, true));
        assert!(!fast(FastPages::OnPower, false));
        assert!(fast(FastPages::Always, false));
    }

    #[test]
    fn titles_are_the_settings_words() {
        assert_eq!(FastPages::ALL.map(|m| m.title()), ["Never", "On power", "Always"]);
    }
}

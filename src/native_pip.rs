//! Port of the model in `NativePiP.swift`: the floating video as the app's own
//! window or as the system's picture in picture. The WebKit calls are stubs.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FloatStyle {
    Search,
    System,
}

impl FloatStyle {
    pub const ALL: [FloatStyle; 2] = [FloatStyle::Search, FloatStyle::System];

    pub fn title(&self) -> &'static str {
        match self {
            FloatStyle::Search => "Search's window",
            FloatStyle::System => "Picture in picture",
        }
    }

    pub fn raw(&self) -> &'static str {
        match self {
            FloatStyle::Search => "search",
            FloatStyle::System => "system",
        }
    }

    pub fn from_raw(text: &str) -> Option<Self> {
        Self::ALL.iter().copied().find(|s| s.raw() == text)
    }
}

/// Whether picture in picture is the choice.
pub fn chosen(style: Option<FloatStyle>) -> bool {
    style == Some(FloatStyle::System)
}

/// What to do with the App Nap activity token as tabs come and go.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Activity {
    Begin,
    Keep,
    End,
}

/// The activity is held only while a tab is in picture in picture.
pub fn settle(active_tabs: usize, held: bool) -> Activity {
    match (active_tabs > 0, held) {
        (true, false) => Activity::Begin,
        (true, true) => Activity::Keep,
        (false, true) => Activity::End,
        (false, false) => Activity::Keep,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn styles_round_trip() {
        for style in FloatStyle::ALL {
            assert_eq!(FloatStyle::from_raw(style.raw()), Some(style));
            assert!(!style.title().is_empty());
        }
        assert_eq!(FloatStyle::from_raw("nope"), None);
    }

    #[test]
    fn system_is_the_pip_choice() {
        assert!(chosen(Some(FloatStyle::System)));
        assert!(!chosen(Some(FloatStyle::Search)));
        assert!(!chosen(None));
    }

    #[test]
    fn activity_follows_the_tabs() {
        assert_eq!(settle(1, false), Activity::Begin);
        assert_eq!(settle(2, true), Activity::Keep);
        assert_eq!(settle(0, true), Activity::End);
        assert_eq!(settle(0, false), Activity::Keep);
    }
}

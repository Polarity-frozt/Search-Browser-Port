//! Port of the state in `Find.swift`: Find on Page's words, its two switches
//! and what the page last answered. The find bar itself is a UI file.

/// Find on Page's state, watched by the bar.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct FindState {
    pub needle: String,
    pub match_case: bool,
    pub whole_words: bool,
    pub missed: bool,
    pub focus: u32,
    /// The page's last answer, as text ("3 of 17").
    pub result: Option<String>,
}

/// Return goes to the next match and Shift+Return to the one before: the
/// field's submit doesn't say which, the key that sent it does.
pub fn forward(shift: bool) -> bool {
    !shift
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn return_goes_forward_shift_return_back() {
        assert!(forward(false));
        assert!(!forward(true));
    }

    #[test]
    fn state_starts_quiet() {
        let state = FindState::default();
        assert!(!state.missed);
        assert_eq!(state.result, None);
    }
}

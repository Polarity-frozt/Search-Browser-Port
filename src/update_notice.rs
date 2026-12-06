//! Port of the logic in `UpdateNotice.swift`: "Update ready" in the window.
//! The card and pill views are UI files.

/// What there is to show for an update stage.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// Swapped in: Restart.
    Ready,
    /// Found, waiting for Install.
    Waiting,
}

/// The updater's stage, as the notice reads it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stage {
    Ready(u32),
    Waiting(u32),
    Other,
}

/// What there is to show for a stage, if anything: a build put away stays
/// away until a newer one is ready.
pub fn shown(stage: Stage, on: bool, hidden: Option<u32>) -> Option<(Kind, u32)> {
    if !on {
        return None;
    }
    match stage {
        Stage::Ready(build) if Some(build) != hidden => Some((Kind::Ready, build)),
        Stage::Waiting(build) if Some(build) != hidden => Some((Kind::Waiting, build)),
        _ => None,
    }
}

pub fn title(kind: Kind) -> &'static str {
    if kind == Kind::Ready {
        "Update ready"
    } else {
        "Update available"
    }
}

pub fn button(kind: Kind) -> &'static str {
    if kind == Kind::Ready {
        "Restart"
    } else {
        "Install"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nothing_when_off_or_nothing_to_show() {
        assert_eq!(shown(Stage::Ready(7), false, None), None);
        assert_eq!(shown(Stage::Other, true, None), None);
    }

    #[test]
    fn ready_and_waiting_show_their_build() {
        assert_eq!(shown(Stage::Ready(7), true, None), Some((Kind::Ready, 7)));
        assert_eq!(shown(Stage::Waiting(8), true, None), Some((Kind::Waiting, 8)));
    }

    #[test]
    fn a_hidden_build_stays_hidden() {
        assert_eq!(shown(Stage::Ready(7), true, Some(7)), None);
        assert_eq!(shown(Stage::Ready(8), true, Some(7)), Some((Kind::Ready, 8)));
    }

    #[test]
    fn words_match_the_kind() {
        assert_eq!(title(Kind::Ready), "Update ready");
        assert_eq!(title(Kind::Waiting), "Update available");
        assert_eq!(button(Kind::Ready), "Restart");
        assert_eq!(button(Kind::Waiting), "Install");
    }
}

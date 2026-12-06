//! Port of the decisions in `PinIconHome.swift`: a pinned row's icon, once
//! the pin has wandered from the page it was pinned at.

/// A pinned row away from its page.
pub fn wandered(pin: Option<&str>, listed: bool, home: Option<&str>, address: Option<&str>) -> bool {
    match (pin, home, address) {
        (Some(_), Some(home), Some(address)) => listed && !same_page(home, address),
        _ => false,
    }
}

/// Two addresses are the same page: equal once a trailing slash is dropped.
fn same_page(one: &str, other: &str) -> bool {
    fn norm(u: &str) -> &str {
        u.strip_suffix('/').unwrap_or(u)
    }
    norm(one) == norm(other)
}

/// Whether a double-click on a pin's square goes home.
/// `opened`: its first click made the pin the one on screen; `live`: it is.
pub fn goes_home(clicks: i32, live: bool, opened: bool, wandered: bool) -> bool {
    if clicks != 2 {
        return false;
    }
    if opened {
        wandered
    } else {
        live
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_listed_pin_with_a_home_and_address_can_wander() {
        assert!(wandered(Some("a"), true, Some("https://x/"), Some("https://y/")));
        assert!(!wandered(Some("a"), false, Some("https://x/"), Some("https://y/")));
        assert!(!wandered(Some("a"), true, Some("https://x/"), Some("https://x")));
        assert!(!wandered(None, true, Some("https://x/"), Some("https://y/")));
        assert!(!wandered(Some("a"), true, None, Some("https://y/")));
    }

    #[test]
    fn double_click_goes_home_only_when_there_is_somewhere_to_go() {
        assert!(goes_home(2, false, true, true));
        assert!(!goes_home(2, false, true, false));
        assert!(goes_home(2, true, false, false));
        assert!(!goes_home(1, true, true, true));
    }
}

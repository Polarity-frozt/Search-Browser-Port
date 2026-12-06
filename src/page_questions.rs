//! Port of the question wording in `PageQuestions.swift`: the same site
//! permission question in a browser or a small popup window. The views are
//! UI files.

/// The line a capture question asks, for a host and what it wants.
pub fn capture_question(host: &str, wants: &str, under: Option<&str>) -> String {
    match wants {
        "location" => format!("{} wants to know your location", host),
        "notifications" => format!("{} wants to send you notifications", host),
        // Safari's question, in fewer words: a yes lets the framed site know
        // you were on this one.
        "cookies" => format!(
            "{} wants to use its cookies and website data on {}, which also lets it see you were there",
            host,
            under.unwrap_or(host)
        ),
        other => format!("{} wants to use your {}", host, other),
    }
}

/// The line a password offer asks, for a login.
pub fn password_offer(changed: bool, user: &str, host: &str) -> String {
    if changed {
        return format!("Update the password for {} on {}?", user, host);
    }
    if user.is_empty() {
        format!("Save this password for {}?", host)
    } else {
        format!("Save the password for {} on {}?", user, host)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_kind_has_its_own_words() {
        assert_eq!(capture_question("a.com", "location", None), "a.com wants to know your location");
        assert_eq!(capture_question("a.com", "notifications", None), "a.com wants to send you notifications");
        assert_eq!(capture_question("a.com", "camera", None), "a.com wants to use your camera");
    }

    #[test]
    fn cookies_name_the_page_under_them() {
        let line = capture_question("frame.com", "cookies", Some("page.com"));
        assert!(line.contains("frame.com"));
        assert!(line.contains("page.com"));
    }

    #[test]
    fn a_password_offer_says_save_or_update() {
        assert_eq!(password_offer(false, "me", "a.com"), "Save the password for me on a.com?");
        assert_eq!(password_offer(false, "", "a.com"), "Save this password for a.com?");
        assert_eq!(password_offer(true, "me", "a.com"), "Update the password for me on a.com?");
    }
}

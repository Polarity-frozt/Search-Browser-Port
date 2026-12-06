//! Port of the callback rules in `AISignIn.swift`: signing in with
//! OpenRouter. The PKCE and network parts are not ported.

/// What the callback address in `tab` came to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Answer {
    /// An ordinary page.
    NotIt,
    /// The sign-in took too long.
    TooLong,
    /// It didn't come back from the site, or carried no usable code.
    NotFrom,
    /// Taken: the code is good.
    Taken(String),
}

/// Whether `url` is the flow's callback, about to load in the flow's tab.
#[allow(clippy::too_many_arguments)]
pub fn intercept(
    url_scheme: &str,
    url_host: &str,
    url_path: &str,
    main_frame: bool,
    tab_matches: bool,
    from_host: Option<&str>,
    site_host: &str,
    code: &str,
    age_secs: u64,
    callback_host: &str,
    callback_path: &str,
) -> Answer {
    if !(url_scheme.eq_ignore_ascii_case("https")
        && url_host.eq_ignore_ascii_case(callback_host)
        && url_path == callback_path
        && main_frame
        && tab_matches)
    {
        return Answer::NotIt;
    }
    if age_secs >= 600 {
        return Answer::TooLong;
    }
    // Sent here by the site, and not by a page the tab wandered to.
    if from_host.map(|h| h.eq_ignore_ascii_case(site_host)).unwrap_or(false)
        && !code.is_empty()
        && code.len() < 1024
    {
        Answer::Taken(code.to_string())
    } else {
        Answer::NotFrom
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[allow(clippy::too_many_arguments)]
    fn ask(scheme: &str, host: &str, path: &str, main: bool, tab: bool, from: Option<&str>, code: &str, age: u64) -> Answer {
        intercept(scheme, host, path, main, tab, from, "openrouter.ai", code, age,
                  "officecommun.com", "/search/ai/callback")
    }

    #[test]
    fn only_the_flows_callback_in_its_tab_counts() {
        assert_eq!(ask("https", "officecommun.com", "/search/ai/callback", true, true, Some("openrouter.ai"), "c", 5), Answer::Taken("c".into()));
        assert_eq!(ask("https", "officecommun.com", "/search/ai/callback", false, true, Some("openrouter.ai"), "c", 5), Answer::NotIt);
        assert_eq!(ask("https", "officecommun.com", "/search/ai/callback", true, false, Some("openrouter.ai"), "c", 5), Answer::NotIt);
        assert_eq!(ask("http", "officecommun.com", "/search/ai/callback", true, true, Some("openrouter.ai"), "c", 5), Answer::NotIt);
        assert_eq!(ask("https", "example.com", "/search/ai/callback", true, true, Some("openrouter.ai"), "c", 5), Answer::NotIt);
        assert_eq!(ask("https", "officecommun.com", "/other", true, true, Some("openrouter.ai"), "c", 5), Answer::NotIt);
    }

    #[test]
    fn ten_minutes_is_too_long() {
        assert_eq!(ask("https", "officecommun.com", "/search/ai/callback", true, true, Some("openrouter.ai"), "c", 600), Answer::TooLong);
        assert_eq!(ask("https", "officecommun.com", "/search/ai/callback", true, true, Some("openrouter.ai"), "c", 599), Answer::Taken("c".into()));
    }

    #[test]
    fn the_code_must_come_from_the_site() {
        assert_eq!(ask("https", "officecommun.com", "/search/ai/callback", true, true, Some("evil.com"), "c", 5), Answer::NotFrom);
        assert_eq!(ask("https", "officecommun.com", "/search/ai/callback", true, true, None, "c", 5), Answer::NotFrom);
        assert_eq!(ask("https", "officecommun.com", "/search/ai/callback", true, true, Some("openrouter.ai"), "", 5), Answer::NotFrom);
        assert_eq!(ask("https", "officecommun.com", "/search/ai/callback", true, true, Some("openrouter.ai"), &"c".repeat(1024), 5), Answer::NotFrom);
    }
}

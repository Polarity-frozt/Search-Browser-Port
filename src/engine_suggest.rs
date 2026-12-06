//! Port of the portable rules in `EngineSuggest.swift`: words your engine
//! thinks you are typing, under the field's own rows. Nothing here leaves the
//! PC: only plain words may.

use crate::address;
use crate::engine::Engine;

/// At most this many rows from the engine.
pub const MOST: usize = 6;
/// Longer than this, it is a paragraph or a paste, not a search.
pub const LONGEST: usize = 80;
/// How long typing has to pause before a question goes out, ms.
pub const PAUSE_MS: u64 = 120;
/// An answer later than this is no use to someone typing, seconds.
pub const PATIENCE: f64 = 0.8;

/// Where each engine answers, OpenSearch's JSON `["words", ["...", ...]]`.
pub fn endpoint(engine: Engine, custom: &str) -> Option<String> {
    Some(match engine {
        Engine::Google => "https://suggestqueries.google.com/complete/search?client=firefox&q=%s".into(),
        Engine::DuckDuckGo => "https://duckduckgo.com/ac/?q=%s&type=list".into(),
        Engine::Bing => "https://www.bing.com/osjson.aspx?query=%s".into(),
        Engine::Ecosia => "https://ac.ecosia.org/autocomplete?q=%s&type=list".into(),
        Engine::Startpage => "https://www.startpage.com/osuggestions?q=%s".into(),
        Engine::Kagi => "https://kagi.com/api/autosuggest?q=%s".into(),
        Engine::Brave => "https://search.brave.com/api/suggest?q=%s".into(),
        Engine::Qwant => "https://api.qwant.com/api/suggest/?q=%s&client=opensearch".into(),
        Engine::Custom => custom_endpoint(custom, false)?,
    })
}

/// A custom engine's address as given in Settings, when it may be asked:
/// https, and with %s where the words go. A test run's fake engine on
/// loopback is allowed too.
pub fn custom_endpoint(custom: &str, testing: bool) -> Option<String> {
    let written = Engine::written(custom);
    if !Engine::accepts(&written) {
        return None;
    }
    let lower = written.to_lowercase();
    if lower.starts_with("https://") {
        return Some(written);
    }
    if testing && lower.starts_with("http://") {
        let host = host_of(&written.replace("%s", "x")).unwrap_or_default();
        if host == "127.0.0.1" || host == "localhost" {
            return Some(written);
        }
    }
    None
}

fn host_of(url: &str) -> Option<String> {
    let rest = url.split_once("://").map(|(_, r)| r)?;
    let authority = rest.split(['/', '?', '#']).next()?;
    let host = authority.rsplit_once('@').map(|(_, h)| h).unwrap_or(authority);
    Some(host.split(':').next()?.to_lowercase())
}

/// Only ever https, except a test run's fake engine on this PC.
pub fn url_for(words: &str, engine: Engine, custom: &str, test: Option<&str>, testing: bool) -> Option<String> {
    let template = test.map(str::to_string).or_else(|| endpoint(engine, custom))?;
    let url = Engine::url_for(words, &template)?;
    let scheme = url.split_once("://")?.0.to_lowercase();
    let host = host_of(&url).unwrap_or_default();
    let loopback = host == "127.0.0.1" || host == "localhost";
    if scheme == "https" {
        return Some(url);
    }
    if test.is_some() && scheme == "http" && loopback {
        return Some(url);
    }
    if engine == Engine::Custom && testing && scheme == "http" && loopback {
        return Some(url);
    }
    None
}

/// Whether these words may leave the PC at all. Only plain words: nothing
/// with a scheme, nothing shaped like a host, a path or an email, nothing
/// long, and nothing that reads like a password or a key.
pub fn sendable(typed: &str) -> bool {
    let text = typed.trim();
    if text.is_empty() || text.chars().count() > LONGEST {
        return false;
    }
    if text.contains('\n') || text.contains('\r') {
        return false;
    }
    // An address the field would go to: a scheme, a host, localhost, an IP.
    if address::url(text).is_some() {
        return false;
    }
    let tokens: Vec<&str> = text.split_whitespace().collect();
    let first = tokens.first().copied().unwrap_or(text);
    // A scheme, of any kind: mailto:x, javascript:..., localhost:3000.
    if let Some(colon) = first.find(':') {
        let head = &first[..colon];
        let starts_letter = head.chars().next().map(|c| c.is_alphabetic()).unwrap_or(false);
        if starts_letter
            && colon + 1 < first.len()
            && head.chars().all(|c| c.is_alphanumeric() || "+.-".contains(c))
        {
            return false;
        }
    }
    // A path on this PC, or one of a project's files.
    if first.starts_with('/')
        || first.starts_with('~')
        || first.starts_with("./")
        || first.starts_with("../")
        || text.contains('\\')
    {
        return false;
    }
    for token in &tokens {
        // Host-like (a dot and no space within it) or a path (a slash).
        if tokens.len() == 1 && (token.contains('.') || token.contains('/')) {
            return false;
        }
        // An email address, anywhere in it.
        if token.contains('@') && token.contains('.') {
            return false;
        }
        if secret_like(token) {
            return false;
        }
    }
    true
}

/// A long run with no space that mixes letters and digits, or reads as a
/// key's encoding: a password, a token, a card or account number.
pub fn secret_like(token: &str) -> bool {
    let letters = token.chars().any(|c| c.is_alphabetic());
    let digits = token.chars().any(|c| c.is_numeric());
    let count = token.chars().count();
    if count >= 12 && letters && digits {
        return true;
    }
    // A long number: a card, a phone, an account.
    if count >= 9 && digits && token.chars().all(|c| c.is_numeric() || c == '-') {
        return true;
    }
    // Long and unbroken, in the alphabet keys are written in.
    if count >= 24
        && token
            .chars()
            .all(|c| c.is_ascii() && (c.is_ascii_alphanumeric() || "+/=_-".contains(c)))
    {
        return true;
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plain_words_are_sendable() {
        assert!(sendable("best pizza near me"));
        assert!(sendable("rust programming"));
        assert!(sendable("c++ tutorial")); // not a scheme: nothing after the colon
    }

    #[test]
    fn addresses_and_paths_are_not() {
        assert!(!sendable("example.com"));
        assert!(!sendable("https://example.com"));
        assert!(!sendable("localhost:3000"));
        assert!(!sendable("mailto:me@example.com"));
        assert!(!sendable("/etc/passwd"));
        assert!(!sendable("~/notes"));
        assert!(!sendable("C:\\Users\\me"));
    }

    #[test]
    fn emails_and_hosts_among_words_are_not() {
        assert!(!sendable("write to me@example.com"));
        // A bare host is refused; with words around it the rule is the tokens'.
        assert!(!sendable("example.com"));
        assert!(sendable("open example.com/x"));
    }

    #[test]
    fn secrets_are_not() {
        assert!(secret_like("hunter2hunter2"));
        assert!(secret_like("4111111111111111"));
        assert!(secret_like("ghp_abcdefghijklmnopqrstuvwxyz0123456789"));
        assert!(!secret_like("pizza"));
        assert!(!secret_like("fifty"));
    }

    #[test]
    fn long_or_multiline_text_is_not() {
        assert!(!sendable(&"a".repeat(81)));
        assert!(!sendable("two\nlines"));
        assert!(!sendable(""));
    }

    #[test]
    fn endpoints_are_the_known_ones() {
        assert!(endpoint(Engine::Google, "").unwrap().starts_with("https://"));
        assert_eq!(endpoint(Engine::Custom, ""), None);
        assert_eq!(endpoint(Engine::Custom, "https://x.y/?q=%s"), Some("https://x.y/?q=%s".into()));
        assert_eq!(custom_endpoint("http://127.0.0.1:9/?q=%s", false), None);
        assert!(custom_endpoint("http://127.0.0.1:9/?q=%s", true).is_some());
    }

    #[test]
    fn only_https_questions_go_out() {
        assert!(url_for("cats", Engine::Google, "", None, false).is_some());
        assert_eq!(url_for("cats", Engine::Custom, "http://x.y/?q=%s", None, false), None);
        assert!(url_for("cats", Engine::Custom, "http://x.y/?q=%s", Some("http://127.0.0.1:9/?q=%s"), true).is_some());
    }
}

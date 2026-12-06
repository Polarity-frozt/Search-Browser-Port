//! Port of `Engine.swift`: the search engines and their templates.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Engine {
    Google,
    DuckDuckGo,
    Bing,
    Ecosia,
    Startpage,
    Kagi,
    Brave,
    Qwant,
    Custom,
}

impl Engine {
    pub const STANDARD: Engine = Engine::Google;

    pub const ALL: &'static [Engine] = &[
        Engine::Google, Engine::DuckDuckGo, Engine::Bing, Engine::Ecosia,
        Engine::Startpage, Engine::Kagi, Engine::Brave, Engine::Qwant, Engine::Custom,
    ];

    pub fn title(&self) -> &'static str {
        match self {
            Engine::Google => "Google",
            Engine::DuckDuckGo => "DuckDuckGo",
            Engine::Bing => "Bing",
            Engine::Ecosia => "Ecosia",
            Engine::Startpage => "Startpage",
            Engine::Kagi => "Kagi",
            Engine::Brave => "Brave Search",
            Engine::Qwant => "Qwant",
            Engine::Custom => "Custom",
        }
    }

    pub fn template(&self, custom: &str) -> String {
        match self {
            Engine::Google => "https://www.google.com/search?q=%s".into(),
            Engine::DuckDuckGo => "https://duckduckgo.com/?q=%s".into(),
            Engine::Bing => "https://www.bing.com/search?q=%s".into(),
            Engine::Ecosia => "https://www.ecosia.org/search?q=%s".into(),
            Engine::Startpage => "https://www.startpage.com/sp/search?query=%s".into(),
            Engine::Kagi => "https://kagi.com/search?q=%s".into(),
            Engine::Brave => "https://search.brave.com/search?q=%s".into(),
            Engine::Qwant => "https://www.qwant.com/?q=%s".into(),
            Engine::Custom => {
                let written = Engine::written(custom);
                if Engine::accepts(&written) {
                    written
                } else {
                    Engine::STANDARD.template("")
                }
            }
        }
    }

    pub fn name(&self, custom: &str) -> String {
        if *self != Engine::Custom {
            return self.title().to_string();
        }
        Engine::bare_host(&Engine::written(custom))
            .unwrap_or_else(|| Engine::STANDARD.title().to_string())
    }

    /// A custom engine's address as people bring it: `{searchTerms}` becomes
    /// `%s`, and a missing scheme gets https://.
    pub fn written(template: &str) -> String {
        let mut text = template.trim().replace("{searchTerms}", "%s");
        if !text.is_empty() && !text.contains("://") {
            text = format!("https://{}", text);
        }
        text
    }

    pub fn accepts(template: &str) -> bool {
        host_of(template).is_some()
    }

    /// A template's host, with any leading "www." dropped.
    pub fn bare_host(template: &str) -> Option<String> {
        host_of(template).map(|h| h.strip_prefix("www.").unwrap_or(&h).to_string())
    }

    /// The address to load for `text`, or None when it is empty.
    pub fn url_for(text: &str, template: &str) -> Option<String> {
        let words = text.trim();
        if words.is_empty() {
            return None;
        }
        let escaped = percent_encode(words);
        Some(template.replace("%s", &escaped))
    }
}

fn host_of(template: &str) -> Option<String> {
    let trimmed = template.trim();
    if !trimmed.contains("%s") {
        return None;
    }
    let a = host_of_plain(&trimmed.replace("%s", "a"))?;
    let b = host_of_plain(&trimmed.replace("%s", "b"))?;
    if a == b {
        Some(a)
    } else {
        None
    }
}

fn host_of_plain(url: &str) -> Option<String> {
    let (scheme, rest) = url.split_once("://")?;
    if !scheme.eq_ignore_ascii_case("http") && !scheme.eq_ignore_ascii_case("https") {
        return None;
    }
    let host = rest
        .split(|c| c == '/' || c == '?' || c == '#' || c == ':')
        .next()?
        .to_lowercase();
    if host.is_empty() {
        None
    } else {
        Some(host)
    }
}

/// Percent-encoding for the unreserved set, as Swift's
/// `addingPercentEncoding(withAllowedCharacters: unreserved)`.
fn percent_encode(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for byte in text.bytes() {
        let unreserved = byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'.' | b'_' | b'~');
        if unreserved {
            out.push(byte as char);
        } else {
            out.push_str(&format!("%{:02X}", byte));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn search_url_escapes_words() {
        assert_eq!(
            Engine::url_for("hello world", &Engine::Google.template("")),
            Some("https://www.google.com/search?q=hello%20world".into())
        );
    }

    #[test]
    fn template_host_must_accept_words() {
        assert!(Engine::accepts("https://example.com/search?q=%s"));
        assert!(!Engine::accepts("https://example.com/search"));
        assert!(!Engine::accepts("ftp://example.com/?q=%s"));
    }

    #[test]
    fn written_adds_scheme_and_replaces_placeholder() {
        assert_eq!(
            Engine::written("example.com/?q={searchTerms}"),
            "https://example.com/?q=%s"
        );
        assert_eq!(Engine::written("https://x.y/?q=%s"), "https://x.y/?q=%s");
    }

    #[test]
    fn bare_host_drops_www() {
        assert_eq!(Engine::bare_host("https://www.google.com/search?q=%s"), Some("google.com".into()));
    }

    #[test]
    fn custom_template_falls_back_when_unusable() {
        let template = Engine::Custom.template("not a template");
        assert_eq!(template, Engine::STANDARD.template(""));
    }

    #[test]
    fn empty_words_have_no_url() {
        assert_eq!(Engine::url_for("   ", &Engine::Google.template("")), None);
    }
}

//! Port of the escaping and the rules in `SiteStyles.swift`: CSS you write,
//! put on every page of that site. The editor and the page plumbing are not
//! ported.

use std::collections::BTreeMap;

/// A JavaScript string literal: JSON's, with the two line separators and
/// `<` spelled out as well.
pub fn literal(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 2);
    out.push('"');
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\u{08}' => out.push_str("\\b"),
            '\u{0C}' => out.push_str("\\f"),
            '\u{2028}' => out.push_str("\\u2028"),
            '\u{2029}' => out.push_str("\\u2029"),
            '<' => out.push_str("\\u003c"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// Your own style per site, kept by host with no www.
#[derive(Debug, Default)]
pub struct SiteStyles {
    pub by_host: BTreeMap<String, String>,
    /// The setting: off, pages get nothing at all.
    pub on: bool,
}

impl SiteStyles {
    pub fn new() -> Self {
        SiteStyles { by_host: BTreeMap::new(), on: true }
    }

    /// What a page of this site is to wear: nothing while the setting is off.
    pub fn css(&self, host: Option<&str>) -> Option<&str> {
        if !self.on {
            return None;
        }
        let host = host?;
        self.by_host.get(host).map(String::as_str).filter(|css| !css.is_empty())
    }

    /// What was written for a site, on or off.
    pub fn written(&self, host: &str) -> &str {
        self.by_host.get(host).map(String::as_str).unwrap_or("")
    }

    pub fn hosts(&self) -> Vec<&str> {
        self.by_host.keys().map(String::as_str).collect()
    }

    /// Nothing but whitespace is no style at all, and the site is forgotten.
    /// Returns whether it changed.
    pub fn set(&mut self, css: &str, host: &str) -> bool {
        let kept = if css.trim().is_empty() { None } else { Some(css.to_string()) };
        if self.by_host.get(host).map(|c| Some(c.as_str())).unwrap_or(None) == kept.as_deref() {
            return false;
        }
        match kept {
            Some(css) => {
                self.by_host.insert(host.to_string(), css);
            }
            None => {
                self.by_host.remove(host);
            }
        }
        true
    }

    pub fn remove(&mut self, host: &str) -> bool {
        self.set("", host)
    }
}

/// The least size of the style editor.
pub const LEAST: (f64, f64) = (340.0, 120.0);

/// The editor pulled by `moved` at the corner under the card's left edge:
/// left and down make it larger. `room`: the window's content size.
pub fn pulled(from: (f64, f64), moved: (f64, f64), room: Option<(f64, f64)>, strip: f64) -> (f64, f64) {
    let most = match room {
        Some((w, h)) if w > 0.0 && h > 0.0 => {
            ((w - 28.0).max(LEAST.0), (h - strip - 8.0 - 14.0 - 150.0).max(LEAST.1))
        }
        _ => (1200.0, 900.0),
    };
    (
        (from.0 - moved.0).max(LEAST.0).min(most.0),
        (from.1 + moved.1).max(LEAST.1).min(most.1),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn literals_escape_what_could_break_out() {
        assert_eq!(literal("a\"b"), "\"a\\\"b\"");
        assert_eq!(literal("a\\b"), "\"a\\\\b\"");
        assert_eq!(literal("a\nb"), "\"a\\nb\"");
        assert_eq!(literal("</script>"), "\"\\u003c/script>\"");
        assert_eq!(literal("l\u{2028}s"), "\"l\\u2028s\"");
        assert_eq!(literal("\u{01}"), "\"\\u0001\"");
    }

    #[test]
    fn off_hides_every_style_but_keeps_them() {
        let mut styles = SiteStyles::new();
        styles.set("body { color: red }", "example.com");
        assert_eq!(styles.css(Some("example.com")), Some("body { color: red }"));
        styles.on = false;
        assert_eq!(styles.css(Some("example.com")), None);
        assert_eq!(styles.written("example.com"), "body { color: red }");
    }

    #[test]
    fn whitespace_forgets_and_repeats_do_nothing() {
        let mut styles = SiteStyles::new();
        assert!(styles.set("a{}", "x"));
        assert!(!styles.set("a{}", "x"));
        assert!(styles.set("   ", "x"));
        assert_eq!(styles.written("x"), "");
        assert!(styles.hosts().is_empty());
    }

    #[test]
    fn pulling_left_and_down_grows_it_within_the_room() {
        let (w, h) = pulled((420.0, 220.0), (-50.0, 30.0), Some((1920.0, 1080.0)), 40.0);
        assert_eq!((w, h), (470.0, 250.0));
        let (w, _) = pulled((420.0, 220.0), (500.0, 0.0), Some((1920.0, 1080.0)), 40.0);
        assert_eq!(w, LEAST.0);
        let (w, _) = pulled((420.0, 220.0), (-5000.0, 0.0), Some((1920.0, 1080.0)), 40.0);
        assert_eq!(w, 1920.0 - 28.0);
    }
}

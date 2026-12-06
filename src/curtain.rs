//! Port of `Curtain.swift`: the hidden-element list, per site.
//!
//! Swift side only - the injected picker/marks JavaScript stays in the
//! original file and will be ported as a JS asset later.

use std::collections::BTreeMap;
use std::time::{SystemTime, UNIX_EPOCH};

/// One hidden thing (Swift: `struct Veil`).
#[derive(Debug, Clone, PartialEq)]
pub struct Veil {
    pub selector: String,
    pub label: String,
    pub note: Option<String>,
    pub date: u64,
    pub print: Option<String>,
    pub family: Option<String>,
    pub shape: Option<Shape>,
}

/// A moved or resized veil (Swift: `Veil.Shape`).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Shape {
    pub width: Option<f64>,
    pub height: Option<f64>,
    pub dx: Option<f64>,
    pub dy: Option<f64>,
}

impl Shape {
    pub fn moved(&self) -> bool {
        self.dx.is_some() || self.dy.is_some()
    }

    pub fn resized(&self) -> bool {
        self.width.is_some() || self.height.is_some()
    }

    pub fn done(&self) -> &'static str {
        match (self.moved(), self.resized()) {
            (true, true) => "Moved and resized",
            (true, false) => "Moved",
            _ => "Resized",
        }
    }
}

impl Veil {
    pub fn new(selector: impl Into<String>, label: impl Into<String>) -> Self {
        Veil {
            selector: selector.into(),
            label: label.into(),
            note: None,
            date: now_secs(),
            print: None,
            family: None,
            shape: None,
        }
    }

    /// FNV-1a over `selector + "\n" + print`, written base 36 with a "v"
    /// prefix - identical to the Swift implementation, so keys match.
    pub fn key(&self) -> String {
        let mut hash: u32 = 2_166_136_261;
        let mut feed = self.selector.clone();
        feed.push('\n');
        feed.push_str(self.print.as_deref().unwrap_or(""));
        for byte in feed.bytes() {
            hash = (hash ^ byte as u32).wrapping_mul(16_777_619);
        }
        format!("v{}", base36(hash))
    }

    /// What finds it on the page: the mark for a checked veil, the selector
    /// for one that isn't.
    pub fn target(&self) -> String {
        match &self.print {
            None => self.selector.clone(),
            Some(_) => format!("[data-office-veiled~=\"{}\"]", self.key()),
        }
    }

    /// Its rule in the site's stylesheet.
    pub fn rule(&self) -> String {
        let inner = match &self.shape {
            Some(shape) => shape_rule(&self.selector, shape),
            None => rule(&self.selector),
        };
        match &self.print {
            None => inner,
            Some(print) => {
                let guarded = format!(
                    r#"{{"k":"{}","s":"{}","p":"{}","f":"{}"}}"#,
                    json_escape(&self.key()),
                    json_escape(&self.selector),
                    json_escape(print),
                    json_escape(self.family.as_deref().unwrap_or(""))
                );
                format!("/*office-guard {}*/\n{}", guarded, inner)
            }
        }
    }
}

/// The hiding rule, with three phantom ids lifting it above a page's own
/// `!important` rules.
pub fn rule(selector: &str) -> String {
    format!(
        ":is({}):not(#office-veiled):not(#office-veiled):not(#office-veiled) {{ display: none !important; }}",
        selector
    )
}

/// The rule for one moved or resized veil.
pub fn shape_rule(selector: &str, shape: &Shape) -> String {
    fn px(value: f64) -> String {
        format!("{}px", value.round() as i64)
    }
    let mut parts: Vec<String> = Vec::new();
    if shape.resized() {
        parts.push("box-sizing: border-box !important".into());
    }
    if let Some(width) = shape.width {
        parts.push(format!("width: {} !important", px(width)));
        parts.push("max-width: none !important".into());
        parts.push("min-width: 0 !important".into());
        parts.push("flex: none !important".into());
    }
    if let Some(height) = shape.height {
        parts.push(format!("height: {} !important", px(height)));
        parts.push("max-height: none !important".into());
        parts.push("min-height: 0 !important".into());
    }
    if shape.moved() {
        parts.push(format!("translate: {} {} !important", px(shape.dx.unwrap_or(0.0)), px(shape.dy.unwrap_or(0.0))));
    }
    format!(
        ":is({}):not(#office-veiled):not(#office-veiled):not(#office-veiled) {{ {}; }}",
        selector,
        parts.join("; ")
    )
}

/// Port of `Curtain`.
#[derive(Debug, Default)]
pub struct Curtain {
    pub by_host: BTreeMap<String, Vec<Veil>>,
}

impl Curtain {
    pub fn new() -> Self {
        Curtain::default()
    }

    /// The host a list belongs to: lowercased, "www." dropped.
    pub fn host_of(url_host: Option<&str>) -> Option<String> {
        let host = url_host?.to_lowercase();
        Some(host.strip_prefix("www.").unwrap_or(&host).to_string())
    }

    pub fn veils(&self, host: Option<&str>) -> &[Veil] {
        match host {
            Some(h) => self.by_host.get(h).map(Vec::as_slice).unwrap_or(&[]),
            None => &[],
        }
    }

    pub fn hide(&mut self, veil: Veil, host: &str) {
        let list = self.by_host.entry(host.to_string()).or_default();
        if list.iter().any(|v| v.selector == veil.selector) {
            return;
        }
        list.push(veil);
    }

    pub fn restore(&mut self, selector: &str, host: &str) {
        if let Some(list) = self.by_host.get_mut(host) {
            list.retain(|v| v.selector != selector);
        }
    }

    pub fn undo(&mut self, host: &str) -> Option<Veil> {
        self.by_host.get_mut(host)?.pop()
    }

    pub fn restore_all(&mut self, host: &str) {
        self.by_host.remove(host);
    }

    /// The site's stylesheet, optionally sparing one selector (peek).
    pub fn css(&self, host: Option<&str>, without_spared: Option<&str>) -> String {
        self.veils(host)
            .iter()
            .filter(|v| Some(v.selector.as_str()) != without_spared)
            .map(Veil::rule)
            .collect::<Vec<_>>()
            .join("\n")
    }
}

fn now_secs() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

fn base36(mut n: u32) -> String {
    const DIGITS: &[u8] = b"0123456789abcdefghijklmnopqrstuvwxyz";
    if n == 0 {
        return "0".into();
    }
    let mut out = Vec::new();
    while n > 0 {
        out.push(DIGITS[(n % 36) as usize]);
        n /= 36;
    }
    out.reverse();
    String::from_utf8(out).unwrap()
}

fn json_escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fnv_key_is_stable_and_base36() {
        let veil = Veil::new(".banner", "Banner");
        let key = veil.key();
        assert!(key.starts_with('v'));
        assert!(key[1..].chars().all(|c| c.is_ascii_alphanumeric()));
        assert_eq!(key, veil.key());
    }

    #[test]
    fn key_changes_with_print() {
        let mut veil = Veil::new(".banner", "Banner");
        let before = veil.key();
        veil.print = Some("div\n\nAd".into());
        assert_ne!(before, veil.key());
    }

    #[test]
    fn unchecked_target_is_selector() {
        let veil = Veil::new(".banner", "Banner");
        assert_eq!(veil.target(), ".banner");
    }

    #[test]
    fn checked_target_is_mark() {
        let mut veil = Veil::new(".banner", "Banner");
        veil.print = Some("div\n\nAd".into());
        assert_eq!(veil.target(), format!("[data-office-veiled~=\"{}\"]", veil.key()));
    }

    #[test]
    fn hiding_rule_has_three_phantom_ids() {
        let rule = rule("#ad");
        assert!(rule.contains(":is(#ad)"));
        assert_eq!(rule.matches("#office-veiled").count(), 3);
        assert!(rule.contains("display: none !important"));
    }

    #[test]
    fn shape_rule_moves_with_translate() {
        let shape = Shape { dx: Some(10.4), dy: Some(-3.0), ..Default::default() };
        let rule = shape_rule("#ad", &shape);
        assert!(rule.contains("translate: 10px -3px !important"));
        assert!(!rule.contains("width:"));
    }

    #[test]
    fn guarded_rule_carries_json_comment() {
        let mut veil = Veil::new(".x", "X");
        veil.print = Some("div\n\nHi \"there\"".into());
        let rule = veil.rule();
        assert!(rule.starts_with("/*office-guard "));
        assert!(rule.contains("\\\"there\\\""));
    }

    #[test]
    fn host_drops_www_and_lowercases() {
        assert_eq!(Curtain::host_of(Some("WWW.Example.COM")), Some("example.com".into()));
        assert_eq!(Curtain::host_of(Some("example.com")), Some("example.com".into()));
        assert_eq!(Curtain::host_of(None), None);
    }

    #[test]
    fn css_joins_rules_and_can_spare_one() {
        let mut curtain = Curtain::new();
        curtain.hide(Veil::new("#a", "A"), "example.com");
        curtain.hide(Veil::new("#b", "B"), "example.com");
        let all = curtain.css(Some("example.com"), None);
        assert!(all.contains("#a") && all.contains("#b"));
        let spared = curtain.css(Some("example.com"), Some("#a"));
        assert!(!spared.contains("#a") && spared.contains("#b"));
    }

    #[test]
    fn undo_takes_last_and_restore_all_clears() {
        let mut curtain = Curtain::new();
        curtain.hide(Veil::new("#a", "A"), "example.com");
        curtain.hide(Veil::new("#b", "B"), "example.com");
        assert_eq!(curtain.undo("example.com").unwrap().selector, "#b");
        curtain.restore_all("example.com");
        assert!(curtain.veils(Some("example.com")).is_empty());
    }
}

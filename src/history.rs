//! Port of the core logic in `History.swift`: where you have been, so the
//! field can finish the address for you. The JSON file and the MainActor
//! machinery are not ported; the rules are.
//!
//! Times are Unix seconds here.

use std::collections::{BTreeMap, BTreeSet};

/// Places kept in the file (and in memory once cut back).
pub const CAP: usize = 2_000;
/// How far memory may run past `CAP` before it is cut, and how many of the
/// newest places the cut keeps whatever they score.
pub const SLACK: usize = 250;
/// Visits counted at most.
pub const MOST_VISITS: u32 = 1_000_000_000;
/// Frecency's month.
pub const FADING: f64 = 30.0 * 86_400.0;

/// `log(1.5)`, as the original weighs a known name: under one fresh visit.
pub fn known_weight() -> f64 {
    (1.5f64).ln()
}

fn split_url(url: &str) -> Option<(&str, &str, &str, Option<&str>, Option<&str>)> {
    let (scheme, rest) = url.split_once("://")?;
    let (rest, fragment) = match rest.split_once('#') {
        Some((r, f)) => (r, Some(f)),
        None => (rest, None),
    };
    let (rest, query) = match rest.split_once('?') {
        Some((r, q)) => (r, Some(q)),
        None => (rest, None),
    };
    let slash = rest.find('/').unwrap_or(rest.len());
    Some((scheme, &rest[..slash], &rest[slash..], query, fragment))
}

fn lowercase_host(authority: &str) -> String {
    let authority = authority.rsplit_once('@').map(|(_, h)| h).unwrap_or(authority);
    if let Some(end) = authority.find(']') {
        return format!("{}{}", &authority[..=end].to_lowercase(), &authority[end + 1..]);
    }
    match authority.rsplit_once(':') {
        Some((host, port)) if port.chars().all(|c| c.is_ascii_digit()) => {
            format!("{}:{}", host.to_lowercase(), port)
        }
        _ => authority.to_lowercase(),
    }
}

/// URL identity ignores fragments, normalizes only the scheme and host, and
/// keeps the spelling and encoding of the path and query intact.
pub fn identity(url: &str) -> String {
    let Some((scheme, authority, path, query, _)) = split_url(url) else {
        return url.to_string();
    };
    let scheme = scheme.to_lowercase();
    let host = lowercase_host(authority);
    let path = if path.is_empty() { "/" } else { path };
    let mut out = format!("{}://{}{}", scheme, host, path);
    if let Some(query) = query {
        out.push('?');
        out.push_str(query);
    }
    out
}

/// A page as it is kept: without a name and password written into its
/// address. None if they can't be taken off.
pub fn kept(url: &str) -> Option<String> {
    let (scheme, authority, path, query, fragment) = split_url(url)?;
    if !authority.contains('@') {
        return Some(url.to_string());
    }
    let host = authority.rsplit_once('@').map(|(_, h)| h).unwrap_or(authority);
    let mut out = format!("{}://{}{}", scheme, host, path);
    if let Some(query) = query {
        out.push('?');
        out.push_str(query);
    }
    if let Some(fragment) = fragment {
        out.push('#');
        out.push_str(fragment);
    }
    Some(out)
}

pub fn is_web(url: &str) -> bool {
    split_url(url)
        .map(|(scheme, ..)| scheme.eq_ignore_ascii_case("http") || scheme.eq_ignore_ascii_case("https"))
        .unwrap_or(false)
}

/// An address as the matching reads it: no scheme, no www, lowercased.
pub fn stripped(address: &str) -> String {
    let mut text = address.trim().to_lowercase();
    for scheme in ["https://", "http://"] {
        if let Some(rest) = text.strip_prefix(scheme) {
            text = rest.to_string();
        }
    }
    if let Some(rest) = text.strip_prefix("www.") {
        text = rest.to_string();
    }
    text
}

/// The address prefixes a visit counts for: host, host/team, host/team/api.
pub fn trail(searchable: &str) -> Vec<String> {
    let own = searchable.strip_suffix('/').unwrap_or(searchable);
    let path = own.split(['?', '#']).next().unwrap_or(own);
    let mut trail: Vec<String> = path
        .char_indices()
        .filter(|(_, c)| *c == '/')
        .map(|(at, _)| path[..at].to_string())
        .collect();
    if path.len() < own.len() {
        trail.push(path.to_string());
    }
    trail.push(own.to_string());
    trail
}

/// A page as kept, with what the field's matching needs already worked out.
#[derive(Debug, Clone, PartialEq)]
pub struct PageText {
    pub address: String,
    pub searchable: String,
    pub host: String,
    pub homepage: bool,
    pub findable: String,
    pub trail: Vec<String>,
    pub weight: f64,
}

pub fn page_text(url: &str, title: &str) -> PageText {
    let shown = match split_url(url) {
        Some((scheme, authority, path, query, _)) => {
            let mut out = format!("{}://{}{}", scheme, authority, path);
            if let Some(query) = query {
                out.push('?');
                out.push_str(query);
            }
            out
        }
        None => url.to_string(),
    };
    let address = crate::address::editable(&shown);
    let searchable = stripped(&address);
    let host = split_url(url).map(|(_, authority, ..)| lowercase_host(authority)).unwrap_or_default();
    let host = host.split(':').next().unwrap_or("").to_string();
    let host = host.strip_prefix("www.").unwrap_or(&host).to_string();
    let path = split_url(url).map(|(_, _, path, ..)| path).unwrap_or("");
    PageText {
        address,
        searchable: searchable.clone(),
        host,
        homepage: path.is_empty() || path == "/",
        findable: format!("{} {}", title.to_lowercase(), searchable),
        trail: trail(&searchable),
        weight: 0.0,
    }
}

/// A visit's frecency at `epoch`: its count, faded by how long ago.
pub fn weight(count: u32, last: u64, epoch: u64) -> f64 {
    count as f64 * (((last as f64 - epoch as f64) / FADING).exp())
}

/// The order the file keeps: count, faded by days since.
pub fn score(count: u32, last: u64, now: u64) -> f64 {
    let days = ((now as f64 - last as f64) / 86_400.0).max(0.0);
    count as f64 * (-days / 30.0).exp()
}

/// How far back Clear History reaches.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Span {
    LastHour,
    Today,
    TodayAndYesterday,
    All,
}

impl Span {
    pub const ALL: [Span; 4] = [Span::LastHour, Span::Today, Span::TodayAndYesterday, Span::All];

    pub fn title(&self) -> &'static str {
        match self {
            Span::LastHour => "The last hour",
            Span::Today => "Today",
            Span::TodayAndYesterday => "Today and yesterday",
            Span::All => "All history",
        }
    }

    /// The earliest moment cleared, or None for all history. `start_of_day`
    /// stands in for the calendar.
    pub fn cutoff(&self, now: u64, start_of_day: impl Fn(u64) -> u64) -> Option<u64> {
        match self {
            Span::LastHour => Some(now.saturating_sub(3600)),
            Span::Today => Some(start_of_day(now)),
            Span::TodayAndYesterday => Some(start_of_day(now).saturating_sub(86_400)),
            Span::All => None,
        }
    }
}

/// A visit as pruning reads it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Visit {
    pub key: String,
    pub last: u64,
    pub count: u32,
}

/// The keys a cut keeps, or None when it isn't past the limit yet: the
/// newest `slack` whatever they score, then the best of the rest.
pub fn prune(visits: &[Visit], now: u64, cap: usize, slack: usize) -> Option<BTreeSet<String>> {
    if visits.len() <= cap + slack {
        return None;
    }
    let mut newest: Vec<&Visit> = visits.iter().collect();
    newest.sort_by(|a, b| b.last.cmp(&a.last));
    let mut kept: BTreeSet<String> = newest.iter().take(slack).map(|v| v.key.clone()).collect();
    let mut rest: Vec<&Visit> = visits.iter().filter(|v| !kept.contains(&v.key)).collect();
    rest.sort_by(|a, b| {
        score(b.count, b.last, now)
            .partial_cmp(&score(a.count, a.last, now))
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    kept.extend(rest.iter().take(cap.saturating_sub(slack)).map(|v| v.key.clone()));
    Some(kept)
}

/// Every word somewhere in the page.
pub fn holds(words: &[Vec<u8>], findable: &str) -> bool {
    let text = findable.as_bytes();
    words.iter().all(|w| crate::fuzzy::contains(text, w))
}

/// 4 address starts with it, 3 a word of the host does, 2 every word starts a
/// word of title or address, 1 found inside a word. Title and path from
/// three letters.
pub fn fit(needle: &[u8], words: &[Vec<u8>], address: &str, findable: &str) -> Option<f64> {
    let address_bytes = address.as_bytes();
    if address_bytes.starts_with(needle) {
        return Some(4.0);
    }
    let path_end = address_bytes
        .iter()
        .position(|b| matches!(b, b'/' | b'?' | b'#'))
        .unwrap_or(address_bytes.len());
    if crate::fuzzy::starts_word(needle, &address_bytes[..path_end]) {
        return Some(3.0);
    }
    if needle.len() < 3 {
        return None;
    }
    let text = findable.as_bytes();
    if words.iter().all(|w| crate::fuzzy::starts_word(w, text)) {
        Some(2.0)
    } else {
        Some(1.0)
    }
}

/// One page as site counting reads it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SiteVisit {
    pub host: String,
    pub searchable: String,
    pub count: u32,
}

/// How often each site has been visited: every page on its host and the
/// host's subdomains, or under its path for one like google.com/maps.
pub fn visits_to(entries: &[SiteVisit], sites: &[String]) -> BTreeMap<String, u32> {
    let wanted: Vec<(String, String, String)> = sites
        .iter()
        .map(|site| {
            let lower = site.to_lowercase();
            let bare = lower.strip_prefix("www.").unwrap_or(&lower).to_string();
            let host = bare.split('/').next().unwrap_or(&bare).to_string();
            let path = bare[host.len()..].to_string();
            (site.clone(), host, path)
        })
        .collect();
    let mut counts: BTreeMap<String, u32> = BTreeMap::new();
    for visit in entries {
        for (site, host, path) in &wanted {
            if !(visit.host == *host || visit.host.ends_with(&format!(".{}", host))) {
                continue;
            }
            if !path.is_empty() {
                if !visit.searchable.starts_with(&format!("{}{}", host, path)) {
                    continue;
                }
                let rest = &visit.searchable[host.len() + path.len()..];
                if !rest.chars().next().map(|c| "/?#".contains(c)).unwrap_or(true) {
                    continue;
                }
            }
            let entry = counts.entry(site.clone()).or_insert(0);
            *entry = entry.saturating_add(visit.count).min(MOST_VISITS);
        }
    }
    counts
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identity_normalizes_only_scheme_and_host() {
        assert_eq!(identity("HTTPS://WWW.Example.COM:8443/A%20b?q=1#frag"), "https://www.example.com:8443/A%20b?q=1");
        assert_eq!(identity("https://example.com"), "https://example.com/");
        assert_eq!(identity("wry:not a url"), "wry:not a url");
    }

    #[test]
    fn kept_takes_a_password_out() {
        assert_eq!(kept("https://me:secret@example.com/x").as_deref(), Some("https://example.com/x"));
        assert_eq!(kept("https://example.com/x").as_deref(), Some("https://example.com/x"));
    }

    #[test]
    fn stripped_drops_scheme_and_www() {
        assert_eq!(stripped("HTTPS://WWW.Example.com/x"), "example.com/x");
        assert_eq!(stripped("http://example.com"), "example.com");
    }

    #[test]
    fn the_trail_is_every_prefix() {
        assert_eq!(trail("example.com/a/b"), vec!["example.com", "example.com/a", "example.com/a/b"]);
        assert_eq!(trail("example.com/"), vec!["example.com"]);
        assert_eq!(trail("example.com/a?x=1"), vec!["example.com", "example.com/a", "example.com/a?x=1"]);
    }

    #[test]
    fn page_text_is_prepared_from_the_address() {
        let text = page_text("https://www.example.com/docs/page", "Docs");
        assert_eq!(text.host, "example.com");
        assert!(!text.homepage);
        assert_eq!(text.searchable, "example.com/docs/page");
        assert!(text.findable.starts_with("docs "));
        let home = page_text("https://example.com/", "");
        assert!(home.homepage);
    }

    #[test]
    fn scores_fade_with_time_and_count() {
        let now = 100 * 86_400 + 30 * 86_400;
        assert_eq!(score(2, now, now), 2.0);
        assert!(score(1, now - 30 * 86_400, now) < score(1, now, now));
        assert!(score(0, now.saturating_sub(9999 * 86_400), now) < 0.0001);
        assert_eq!(score(1, now + 86_400, now), 1.0); // future clamps to 0 days
    }

    #[test]
    fn spans_have_their_cutoffs() {
        let day = 86_400;
        let start_of_day = |t: u64| t - t % day;
        let now = 10 * day + 500;
        assert_eq!(Span::LastHour.cutoff(now, start_of_day), Some(now - 3600));
        assert_eq!(Span::Today.cutoff(now, start_of_day), Some(10 * day));
        assert_eq!(Span::TodayAndYesterday.cutoff(now, start_of_day), Some(9 * day));
        assert_eq!(Span::All.cutoff(now, start_of_day), None);
    }

    #[test]
    fn pruning_keeps_the_newest_and_the_best() {
        let now = 1000 * 86_400;
        let mut visits: Vec<Visit> = (0..6)
            .map(|i| Visit { key: format!("k{}", i), last: now - i as u64 * 86_400, count: i as u32 })
            .collect();
        assert_eq!(prune(&visits, now, 10, 2), None); // under cap+slack
        visits.push(Visit { key: "loved".into(), last: now - 10 * 86_400, count: 1000 });
        let kept = prune(&visits, now, 3, 2).unwrap();
        assert!(kept.contains("k0")); // newest
        assert!(kept.contains("k1"));
        assert!(kept.contains("loved")); // best of the rest
        assert_eq!(kept.len(), 3);
    }

    #[test]
    fn fit_ranks_address_then_host_then_words() {
        let words = vec![b"exa".to_vec()];
        assert_eq!(fit(b"exa", &words, "example.com/x", "example.com/x"), Some(4.0));
        assert_eq!(fit(b"com", &words, "example.com/x", "example.com/x"), Some(3.0));
        assert_eq!(fit(b"xyz", &words, "example.com/x", "example xyz"), Some(2.0));
        assert_eq!(fit(b"ex", &words, "example.com/x", "example.com/x"), Some(4.0));
        assert_eq!(fit(b"yp", &words, "example.com/x", "example.com/x"), None); // under 3 letters
    }

    #[test]
    fn site_counts_follow_hosts_and_paths() {
        let entries = vec![
            SiteVisit { host: "example.com".into(), searchable: "example.com/a".into(), count: 2 },
            SiteVisit { host: "sub.example.com".into(), searchable: "sub.example.com/b".into(), count: 3 },
            SiteVisit { host: "google.com".into(), searchable: "google.com/maps/x".into(), count: 5 },
            SiteVisit { host: "google.com".into(), searchable: "google.com/search?q=x".into(), count: 7 },
        ];
        let counts = visits_to(&entries, &["example.com".into(), "google.com/maps".into()]);
        assert_eq!(counts["example.com"], 5);
        assert_eq!(counts["google.com/maps"], 5);
    }

    #[test]
    fn known_weight_is_log_one_and_a_half() {
        assert!((known_weight() - 0.405465).abs() < 1e-5);
    }
}

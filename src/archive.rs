//! Port of the logic in `Archive.swift`: the tabs Search closed by itself,
//! kept newest first for thirty days or the last five hundred.
//!
//! Dates are Unix seconds here. The SwiftUI panel is not ported.

/// One tab Search closed, as the archive keeps it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Archived {
    pub id: [u8; 16],
    pub url: String,
    pub title: String,
    /// When it was closed, in Unix seconds.
    pub closed: u64,
}

impl Archived {
    pub fn label(&self) -> String {
        if self.title.is_empty() {
            let rest = self.url.split_once("://").map(|(_, r)| r).unwrap_or(&self.url);
            without_www(rest)
        } else {
            self.title.clone()
        }
    }

    pub fn site(&self) -> String {
        without_www(host_of(&self.url).as_deref().unwrap_or(&self.url))
    }
}

/// Kept at most: far more than anybody scrolls back through.
pub const CAP: usize = 500;
/// Kept for a month.
pub const LASTS: u64 = 30 * 86_400;

/// Newest first, a month at most, and no more than the cap.
pub fn trimmed(list: &[Archived], now: u64) -> Vec<Archived> {
    let since = now.saturating_sub(LASTS);
    let mut kept: Vec<Archived> = list.iter().filter(|t| t.closed >= since).cloned().collect();
    kept.sort_by(|a, b| b.closed.cmp(&a.closed));
    kept.truncate(CAP);
    kept
}

/// What the list shows: past the month, nothing; and, with words typed,
/// what has all of them in its title or address.
pub fn listed(tabs: &[Archived], hunt: &str, now: u64) -> Vec<Archived> {
    let words: Vec<String> = hunt.to_lowercase().split_whitespace().map(str::to_string).collect();
    trimmed(tabs, now)
        .into_iter()
        .filter(|tab| {
            let text = format!("{} {}", tab.title, tab.url).to_lowercase();
            words.iter().all(|w| text.contains(w.as_str()))
        })
        .collect()
}

/// A page already here moves to the top.
pub fn add(tabs: &mut Vec<Archived>, url: &str, title: &str, closed: u64, now: u64) {
    tabs.retain(|t| t.url != url);
    tabs.insert(0, Archived { id: [0; 16], url: url.to_string(), title: title.to_string(), closed });
    let kept = trimmed(tabs, now);
    *tabs = kept;
}

fn host_of(url: &str) -> Option<String> {
    let rest = url.split_once("://").map(|(_, r)| r).unwrap_or(url);
    let host = rest.split(|c| c == '/' || c == '?' || c == '#').next()?;
    if host.is_empty() {
        None
    } else {
        Some(host.to_string())
    }
}

fn without_www(host: &str) -> String {
    host.strip_prefix("www.").unwrap_or(host).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tab(url: &str, title: &str, closed: u64) -> Archived {
        Archived { id: [0; 16], url: url.into(), title: title.into(), closed }
    }

    #[test]
    fn trims_old_and_excess_and_sorts_newest_first() {
        let now = 10 * LASTS;
        let list = vec![
            tab("https://a/", "A", now - 1),
            tab("https://b/", "B", now - 2 * LASTS), // older than a month
            tab("https://c/", "C", now),
        ];
        let kept = trimmed(&list, now);
        assert_eq!(kept.len(), 2);
        assert_eq!(kept[0].url, "https://c/");
    }

    #[test]
    fn cap_is_respected() {
        let now = 1000;
        let list: Vec<_> = (0..CAP as u64 + 5).map(|i| tab(&format!("https://x/{}/", i), "T", now)).collect();
        assert_eq!(trimmed(&list, now).len(), CAP);
    }

    #[test]
    fn listed_needs_every_word() {
        let now = 10;
        let list = vec![tab("https://news.example/", "Big News", now), tab("https://other.example/", "Other", now)];
        assert_eq!(listed(&list, "news big", now).len(), 1);
        assert_eq!(listed(&list, "missing", now).len(), 0);
        assert_eq!(listed(&list, "", now).len(), 2);
    }

    #[test]
    fn labels_fall_back_to_the_address() {
        assert_eq!(tab("https://www.example.com/page", "", 0).label(), "example.com/page");
        assert_eq!(tab("https://www.example.com/page", "T", 0).label(), "T");
        assert_eq!(tab("https://www.example.com/page", "", 0).site(), "example.com");
    }

    #[test]
    fn adding_moves_an_address_to_the_top() {
        let mut tabs = vec![tab("https://a/", "A", 5)];
        add(&mut tabs, "https://a/", "A2", 6, 10);
        assert_eq!(tabs.len(), 1);
        assert_eq!(tabs[0].title, "A2");
    }
}

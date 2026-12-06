//! Port of the model and pure logic in `Bookmarks.swift`: folders and sites,
//! kept in a small file. The SwiftUI list and the file are not ported.

use crate::address;
use crate::fuzzy;
use crate::history;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Bookmark {
    pub id: u64,
    pub title: String,
    /// None for a folder.
    pub url: Option<String>,
    pub children: Option<Vec<Bookmark>>,
}

impl Bookmark {
    pub fn is_folder(&self) -> bool {
        self.url.is_none()
    }

    /// A bookmark whose name was emptied: on the bar it is its icon alone.
    /// A folder always has a name.
    pub fn unnamed(&self) -> bool {
        !self.is_folder() && self.title.trim().is_empty()
    }

    /// What a list reads it as: its name, or for one without, its address as
    /// the address field shows it.
    pub fn label(&self) -> String {
        if !self.unnamed() {
            return self.title.clone();
        }
        match &self.url {
            Some(url) => pretty_url(url).unwrap_or_else(|| url.clone()),
            None => String::new(),
        }
    }

    pub fn host(&self) -> Option<String> {
        self.url.as_deref().and_then(host_of)
    }

    pub fn site(title: &str, url: &str) -> Bookmark {
        Bookmark {
            id: 0,
            title: if title.is_empty() { pretty_url(url).unwrap_or_else(|| url.to_string()) } else { title.to_string() },
            url: Some(url.to_string()),
            children: None,
        }
    }

    pub fn folder(title: &str, children: Vec<Bookmark>) -> Bookmark {
        Bookmark { id: 0, title: title.to_string(), url: None, children: Some(children) }
    }
}

fn host_of(url: &str) -> Option<String> {
    let rest = url.split_once("://").map(|(_, r)| r).unwrap_or(url);
    let authority = rest.split(['/', '?', '#']).next()?;
    let host = authority.rsplit_once('@').map(|(_, h)| h).unwrap_or(authority);
    let host = host.split(':').next()?.to_lowercase();
    if host.is_empty() {
        None
    } else {
        Some(host)
    }
}

fn pretty_url(url: &str) -> Option<String> {
    let (_, rest) = url.split_once("://")?;
    let slash = rest.find('/').unwrap_or(rest.len());
    let host = &rest[..slash];
    let path = &rest[slash..];
    Some(address::pretty(host, path))
}

/// How many sites, folders followed.
pub fn count(nodes: &[Bookmark]) -> usize {
    nodes
        .iter()
        .map(|node| match &node.children {
            Some(children) if node.is_folder() => count(children),
            _ => usize::from(!node.is_folder()),
        })
        .sum()
}

/// Every site in the list, in order, folders opened.
pub fn urls(nodes: &[Bookmark]) -> Vec<String> {
    let mut out = Vec::new();
    for node in nodes {
        if node.is_folder() {
            out.extend(urls(node.children.as_deref().unwrap_or(&[])));
        } else if let Some(url) = &node.url {
            out.push(url.clone());
        }
    }
    out
}

/// Every folder in the tree, each with how deep it sits.
pub fn folders(nodes: &[Bookmark], depth: usize) -> Vec<(Bookmark, usize)> {
    let mut out = Vec::new();
    for node in nodes {
        if !node.is_folder() {
            continue;
        }
        out.push((node.clone(), depth));
        out.extend(folders(node.children.as_deref().unwrap_or(&[]), depth + 1));
    }
    out
}

/// Every site and folder whose title or address holds all the words, with
/// the folders it sits in - the rule chrome.bookmarks.search keeps.
pub fn matches(nodes: &[Bookmark], text: &str) -> Vec<(Bookmark, Vec<String>)> {
    let words: Vec<String> = text.to_lowercase().split(' ').map(str::to_string).collect();
    if words.is_empty() || text.is_empty() {
        return Vec::new();
    }
    fn walk(nodes: &[Bookmark], path: &[String], words: &[String]) -> Vec<(Bookmark, Vec<String>)> {
        let mut out = Vec::new();
        for node in nodes {
            let hay = format!("{} {}", node.title, node.url.as_deref().unwrap_or("")).to_lowercase();
            if words.iter().all(|w| hay.contains(w.as_str())) {
                out.push((node.clone(), path.to_vec()));
            }
            let mut below = path.to_vec();
            below.push(node.title.clone());
            out.extend(walk(node.children.as_deref().unwrap_or(&[]), &below, words));
        }
        out
    }
    walk(nodes, &[], &words)
}

/// The folders `id` sits in, outermost first; empty at the top level, None
/// when it isn't here at all.
pub fn path(nodes: &[Bookmark], id: u64) -> Option<Vec<Bookmark>> {
    fn walk(nodes: &[Bookmark], above: &[Bookmark], id: u64) -> Option<Vec<Bookmark>> {
        for node in nodes {
            if node.id == id {
                return Some(above.to_vec());
            }
            if let Some(kids) = &node.children {
                let mut next = above.to_vec();
                next.push(node.clone());
                if let Some(found) = walk(kids, &next, id) {
                    return Some(found);
                }
            }
        }
        None
    }
    walk(nodes, &[], id)
}

/// The folder `id` sits in, None at the top level.
pub fn parent(nodes: &[Bookmark], id: u64) -> Option<u64> {
    path(nodes, id)?.last().map(|b| b.id)
}

/// One site as the address field looks for it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Site {
    pub name: String,
    pub title: String,
    pub address: String,
    pub url: String,
    /// Name and address together, to search both at once.
    pub findable: String,
}

/// Every site, folders opened: only places to go (no javascript:).
pub fn sites(nodes: &[Bookmark]) -> Vec<Site> {
    let mut out = Vec::new();
    for node in nodes {
        if node.is_folder() {
            out.extend(sites(node.children.as_deref().unwrap_or(&[])));
            continue;
        }
        let Some(url) = &node.url else { continue };
        let scheme = url.split_once("://").map(|(s, _)| s.to_lowercase()).unwrap_or_default();
        if !["http", "https", "file"].contains(&scheme.as_str()) {
            continue;
        }
        let title = if node.unnamed() { String::new() } else { node.title.clone() };
        let lowered = title.to_lowercase();
        let address = history::stripped(url);
        out.push(Site {
            name: title,
            title: lowered.clone(),
            address,
            url: url.clone(),
            findable: format!("{} {}", lowered, history::stripped(url)),
        });
    }
    out
}

/// A row the field could offer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Suggestion {
    pub key: String,
    pub title: String,
    pub url: String,
}

/// The sites for what is typed in the address field, the best `limit`
/// first: every word, in any order, in the name or the address, allowing a
/// typo. Those found only through a typo come apart, in `slips`.
pub fn places(nodes: &[Bookmark], typed: &str, limit: usize) -> (Vec<Suggestion>, Vec<Suggestion>) {
    let needle = typed.trim().to_lowercase();
    let words: Vec<String> = needle.split_whitespace().map(str::to_string).collect();
    let Some(first) = words.first() else { return (Vec::new(), Vec::new()) };
    if needle.chars().count() < 2 {
        return (Vec::new(), Vec::new());
    }
    let bare = history::stripped(&needle);
    let list = sites(nodes);
    let typed_words: Vec<Vec<u8>> = words.iter().map(|w| w.as_bytes().to_vec()).collect();
    let mut best: Vec<(Site, i32)> = Vec::new();
    for site in list {
        let Some(found) = fuzzy::match_words(&typed_words, &site.findable) else { continue };
        let score = if found == 0 {
            0
        } else if site.address.starts_with(&bare) {
            3
        } else if site.title.starts_with(&needle)
            || site.title.split(' ').any(|w| w.starts_with(first.as_str()))
        {
            2
        } else {
            1
        };
        let at = best
            .iter()
            .position(|(other, other_score)| {
                score > *other_score
                    || (score == *other_score && site.address.chars().count() < other.address.chars().count())
            })
            .unwrap_or(best.len());
        if at >= limit {
            continue;
        }
        best.insert(at, (site, score));
        if best.len() > limit {
            best.pop();
        }
    }
    let make = |(site, _): &(Site, i32)| Suggestion {
        key: crate::address::editable(&site.url),
        title: site.name.clone(),
        url: site.url.clone(),
    };
    (
        best.iter().filter(|(_, score)| *score > 0).map(make).collect(),
        best.iter().filter(|(_, score)| *score == 0).map(make).collect(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tree() -> Vec<Bookmark> {
        vec![Bookmark {
            id: 1,
            title: "Dev".into(),
            url: None,
            children: Some(vec![
                Bookmark { id: 2, title: "Rust".into(), url: Some("https://www.rust-lang.org/".into()), children: None },
                Bookmark {
                    id: 3,
                    title: "Nested".into(),
                    url: None,
                    children: Some(vec![Bookmark { id: 4, title: "".into(), url: Some("https://example.com/x".into()), children: None }]),
                },
            ]),
        }]
    }

    #[test]
    fn counts_and_urls_follow_folders() {
        assert_eq!(count(&tree()), 2);
        assert_eq!(urls(&tree()), vec!["https://www.rust-lang.org/", "https://example.com/x"]);
    }

    #[test]
    fn folders_know_their_depth() {
        let found = folders(&tree(), 0);
        assert_eq!(found.len(), 2);
        assert_eq!((found[0].0.title.as_str(), found[0].1), ("Dev", 0));
        assert_eq!((found[1].0.title.as_str(), found[1].1), ("Nested", 1));
    }

    #[test]
    fn matching_needs_every_word() {
        let found = matches(&tree(), "rust lang");
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].0.id, 2);
        assert_eq!(matches(&tree(), "dev"), vec![(tree()[0].clone(), Vec::new())]);
        assert!(matches(&tree(), "").is_empty());
    }

    #[test]
    fn paths_and_parents() {
        assert_eq!(path(&tree(), 4).unwrap().iter().map(|b| b.id).collect::<Vec<_>>(), vec![1, 3]);
        assert_eq!(parent(&tree(), 4), Some(3));
        assert_eq!(parent(&tree(), 1), None);
        assert_eq!(path(&tree(), 99), None);
    }

    #[test]
    fn an_unnamed_bookmark_reads_as_its_address() {
        let one = Bookmark { id: 1, title: "  ".into(), url: Some("https://www.example.com/a".into()), children: None };
        assert!(one.unnamed());
        assert_eq!(one.label(), "example.com/a");
        assert!(!Bookmark::folder("F", vec![]).unnamed());
    }

    #[test]
    fn places_rank_address_then_name_then_typos() {
        let nodes = tree();
        let (found, slips) = places(&nodes, "rust", 5);
        assert_eq!(found[0].url, "https://www.rust-lang.org/");
        assert!(slips.is_empty());
        // A typo still finds it, in the slips.
        let (found, slips) = places(&nodes, "ruzt", 5);
        assert!(found.is_empty(), "{:?}", found);
        assert_eq!(slips[0].url, "https://www.rust-lang.org/");
        // One letter is too little.
        assert_eq!(places(&nodes, "r", 5), (Vec::new(), Vec::new()));
    }
}

//! Port of the list logic in `Loot.swift`: what you have kept, the memory of
//! downloads. Files you asked for are yours; only the list is managed here.

use std::path::Path;

/// One file kept, as the list remembers it.
#[derive(Debug, Clone, PartialEq)]
pub struct Keep {
    pub name: String,
    pub from: String,
    pub path: String,
    pub date: u64,
    /// Where the file came from, for Copy Address.
    pub address: Option<String>,
}

impl Keep {
    pub fn still_there(&self) -> bool {
        Path::new(&self.path).exists()
    }
}

/// The address as another app can fetch it: http or https only, and a
/// password in it goes nowhere. A blob: or data: address means nothing
/// outside its page.
pub fn address_of(url: &str) -> Option<String> {
    let (scheme, rest) = url.split_once("://")?;
    let scheme = scheme.to_lowercase();
    if !(scheme == "http" || scheme == "https") {
        return None;
    }
    // Drop user:password@ before the host.
    let authority_end = rest.find('/').unwrap_or(rest.len());
    let authority = &rest[..authority_end];
    let rest = match authority.rfind('@') {
        Some(at) => &rest[at + 1..],
        None => rest,
    };
    Some(format!("{}://{}", scheme, rest))
}

/// The kept list of one profile.
#[derive(Debug, Default)]
pub struct Loot {
    pub kept: Vec<Keep>,
    /// Written to disk: not the list of a profile deleted this run.
    pub persists: bool,
}

/// Fifty is more than anybody scrolls back through.
pub const CAP: usize = 50;

impl Loot {
    pub fn new(persists: bool) -> Self {
        Loot { kept: Vec::new(), persists }
    }

    pub fn add(&mut self, keep: Keep) {
        self.kept.retain(|k| k.path != keep.path);
        self.kept.insert(0, keep);
        if self.kept.len() > CAP {
            self.kept.truncate(CAP);
        }
    }

    pub fn forget(&mut self, path: &str) {
        self.kept.retain(|k| k.path != path);
    }

    /// Only the list is emptied. Files you asked for are yours.
    pub fn forget_all(&mut self) {
        self.kept.clear();
    }

    /// History cleared: the addresses are a list of where you have been.
    /// The files stay listed.
    pub fn forget_addresses(&mut self) {
        for keep in &mut self.kept {
            keep.address = None;
        }
    }

    /// The same, for the files fetched at or after `cutoff` only.
    pub fn forget_addresses_since(&mut self, cutoff: u64) {
        for keep in &mut self.kept {
            if keep.date >= cutoff {
                keep.address = None;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn keep(path: &str, date: u64) -> Keep {
        Keep { name: "f".into(), from: "s".into(), path: path.into(), date, address: Some("https://a/".into()) }
    }

    #[test]
    fn a_password_never_goes_out() {
        assert_eq!(address_of("https://user:secret@example.com/a?b=1"), Some("https://example.com/a?b=1".into()));
        assert_eq!(address_of("http://example.com/"), Some("http://example.com/".into()));
    }

    #[test]
    fn only_web_addresses() {
        assert_eq!(address_of("blob:https://example.com/x"), None);
        assert_eq!(address_of("data:text/html,hi"), None);
        assert_eq!(address_of("file:///C:/x"), None);
    }

    #[test]
    fn adding_moves_to_the_top_and_caps() {
        let mut loot = Loot::new(true);
        for i in 0..(CAP + 5) {
            loot.add(keep(&format!("p{}", i), i as u64));
        }
        assert_eq!(loot.kept.len(), CAP);
        assert_eq!(loot.kept[0].path, format!("p{}", CAP + 4));
        loot.add(keep("p10", 99));
        assert_eq!(loot.kept[0].path, "p10");
        assert_eq!(loot.kept.iter().filter(|k| k.path == "p10").count(), 1);
    }

    #[test]
    fn forgetting_addresses_keeps_the_files() {
        let mut loot = Loot::new(true);
        loot.add(keep("a", 1));
        loot.add(keep("b", 5));
        loot.forget_addresses();
        assert_eq!(loot.kept.len(), 2);
        assert!(loot.kept.iter().all(|k| k.address.is_none()));

        loot.add(keep("c", 9));
        loot.forget_addresses_since(6);
        assert_eq!(loot.kept.iter().find(|k| k.path == "c").unwrap().address, None);
        assert_eq!(loot.kept.iter().find(|k| k.path == "b").unwrap().address, None);
    }

    #[test]
    fn forget_removes_one() {
        let mut loot = Loot::new(true);
        loot.add(keep("a", 1));
        loot.forget("a");
        assert!(loot.kept.is_empty());
    }
}

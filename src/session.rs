//! Port of `Session.swift`: what was open last time - a list of addresses
//! and their names, and which one you were looking at.
//!
//! The JSON file layer is not ported yet (no JSON crate); the data model and
//! the `fresh` logic are.

use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq)]
pub struct Entry {
    pub url: String,
    pub title: String,
    pub pin: Option<String>,
    /// The name you gave the tab, when you gave it one.
    pub name: Option<String>,
    /// A pin's own page, the one it was pinned at.
    pub home: Option<String>,
    /// The group this ordinary tab belongs to, if any.
    pub group_id: Option<[u8; 16]>,
    /// A pin's identity, the same in every window.
    pub pin_id: Option<[u8; 16]>,
    /// When you last left the tab.
    pub touched: Option<u64>,
    pub let_go: Option<u64>,
    /// A pin kept as a row. None for a square.
    pub listed: Option<bool>,
    /// Silenced by hand.
    pub muted: bool,
    /// An open tab's identity while twins are on.
    pub twin_id: Option<[u8; 16]>,
    /// The id of the tab while it sits in a small window.
    pub lifted: Option<[u8; 16]>,
    /// A pin never looked at.
    pub unseen: Option<bool>,
}

impl Entry {
    pub fn tab(url: impl Into<String>, title: impl Into<String>) -> Self {
        Entry {
            url: url.into(),
            title: title.into(),
            pin: None,
            name: None,
            home: None,
            group_id: None,
            pin_id: None,
            touched: None,
            let_go: None,
            listed: None,
            muted: false,
            twin_id: None,
            lifted: None,
            unseen: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Shape {
    pub tabs: Vec<Entry>,
    pub active: i32,
    /// None in sessions written before tab groups existed.
    pub groups: Option<Vec<crate::tab_group::TabGroup>>,
    /// Indices in `tabs`, so restored tabs can have new live identities.
    pub splits: Vec<Split>,
}

impl Shape {
    pub fn empty() -> Self {
        Shape { tabs: Vec::new(), active: 0, groups: None, splits: Vec::new() }
    }
}

/// A split, its pages by their place in `tabs`.
#[derive(Debug, Clone, PartialEq)]
pub struct Split {
    pub tabs: Vec<usize>,
    pub axis: Axis,
    pub sizes: Vec<f64>,
    /// The page last focused, by its place in `tabs`.
    pub focused: Option<usize>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Axis {
    Horizontal,
    Vertical,
}

/// A row as a fresh start leaves it: keep pins, named tabs, and tabs in
/// groups (with the groups); drop everything else. No tab is in front.
pub fn fresh(shape: &Shape) -> Shape {
    let groups = shape.groups.clone().unwrap_or_default();
    let grouped: Vec<[u8; 16]> = groups.iter().map(|g| g.id).collect();
    let mut places: HashMap<usize, usize> = HashMap::new();
    let mut tabs: Vec<Entry> = Vec::new();
    for (index, entry) in shape.tabs.iter().enumerate() {
        let kept = entry.pin.is_some()
            || entry.name.is_some()
            || entry.group_id.map(|g| grouped.contains(&g)).unwrap_or(false);
        if kept {
            places.insert(index, tabs.len());
            tabs.push(entry.clone());
        }
    }
    let kept_groups: Vec<_> = groups
        .into_iter()
        .filter(|group| tabs.iter().any(|t| t.group_id == Some(group.id)))
        .collect();
    let splits = shape
        .splits
        .iter()
        .filter_map(|pair| {
            let moved: Vec<usize> = pair.tabs.iter().filter_map(|t| places.get(t).copied()).collect();
            if moved.len() != pair.tabs.len() {
                return None;
            }
            Some(Split {
                tabs: moved,
                axis: pair.axis,
                sizes: pair.sizes.clone(),
                focused: pair.focused.and_then(|f| places.get(&f).copied()),
            })
        })
        .collect();
    Shape {
        tabs,
        active: -1,
        groups: if kept_groups.is_empty() { None } else { Some(kept_groups) },
        splits,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tab_group::TabGroup;

    fn pinned(letter: &str) -> Entry {
        Entry { pin: Some(letter.into()), ..Entry::tab("https://a.example/", "A") }
    }

    #[test]
    fn fresh_keeps_pins_named_and_grouped_tabs() {
        let group = TabGroup::new([1; 16], "g");
        let grouped = Entry { group_id: Some(group.id), ..Entry::tab("https://b.example/", "B") };
        let named = Entry { name: Some("Mine".into()), ..Entry::tab("https://c.example/", "C") };
        let plain = Entry::tab("https://d.example/", "D");
        let shape = Shape {
            tabs: vec![pinned("a"), grouped, named, plain],
            active: 2,
            groups: Some(vec![group.clone()]),
            splits: Vec::new(),
        };
        let fresh = fresh(&shape);
        assert_eq!(fresh.tabs.len(), 3);
        assert_eq!(fresh.active, -1);
        assert_eq!(fresh.groups, Some(vec![group]));
    }

    #[test]
    fn fresh_drops_empty_groups() {
        let group = TabGroup::new([2; 16], "g");
        let shape = Shape {
            tabs: vec![Entry::tab("https://x.example/", "X")],
            active: 0,
            groups: Some(vec![group]),
            splits: Vec::new(),
        };
        let fresh = fresh(&shape);
        assert_eq!(fresh.groups, None);
    }

    #[test]
    fn splits_stay_only_when_all_pages_do() {
        let pair = Split { tabs: vec![0, 1], axis: Axis::Horizontal, sizes: vec![0.5, 0.5], focused: Some(1) };
        let shape = Shape {
            tabs: vec![pinned("a"), Entry::tab("https://plain.example/", "P")],
            active: 0,
            groups: None,
            splits: vec![pair.clone()],
        };
        let kept = fresh(&shape);
        assert!(kept.splits.is_empty());

        let shape = Shape { tabs: vec![pinned("a"), pinned("b")], ..shape };
        let kept = fresh(&shape);
        assert_eq!(kept.splits.len(), 1);
        assert_eq!(kept.splits[0].tabs, vec![0, 1]);
        assert_eq!(kept.splits[0].focused, Some(1));
    }
}

//! Port of the pure logic in `Twins.swift`: same tabs in every window.
//! The Browser wiring and WebKit views are not ported.

use std::collections::{BTreeMap, HashMap, HashSet};

use crate::tab_group::TabGroup;

/// An open tab as every window of its profile lists it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TwinDef {
    pub id: u64,
    pub url: String,
    pub title: String,
    pub name: Option<String>,
    pub group: Option<[u8; 16]>,
}

/// Where each tab of the new row comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Place {
    /// One this window has, by its place in the row it had.
    Kept(usize),
    /// One made for a twin, by its place among the twins.
    Made(usize),
}

/// A window's open tabs, by their twins (None for one that is the window's
/// alone), set against the twins as they now are. Also the places that go.
pub fn plan(current: &[Option<u64>], twins: &[u64], known: &HashSet<u64>) -> (Vec<Place>, Vec<usize>) {
    let mut position: HashMap<u64, usize> = HashMap::new();
    for (index, id) in twins.iter().enumerate() {
        position.entry(*id).or_insert(index);
    }
    let mut held: HashMap<usize, usize> = HashMap::new();
    // The window's own tabs, by the twin they came after (-1: first).
    let mut after: BTreeMap<isize, Vec<usize>> = BTreeMap::new();
    let mut gone: Vec<usize> = Vec::new();
    let mut last: isize = -1;
    for (index, id) in current.iter().enumerate() {
        match id {
            Some(id) if position.contains_key(id) => {
                let at = position[id];
                // One tab for each twin: a second one goes.
                if held.contains_key(&at) {
                    gone.push(index);
                    continue;
                }
                held.insert(at, index);
                last = at as isize;
            }
            Some(id) if known.contains(id) => gone.push(index),
            _ => after.entry(last).or_default().push(index),
        }
    }
    let mut order: Vec<Place> = after
        .get(&-1)
        .map(|list| list.iter().map(|i| Place::Kept(*i)).collect())
        .unwrap_or_default();
    for at in 0..twins.len() {
        order.push(held.get(&at).map(|i| Place::Kept(*i)).unwrap_or(Place::Made(at)));
        if let Some(list) = after.get(&(at as isize)) {
            order.extend(list.iter().map(|i| Place::Kept(*i)));
        }
    }
    (order, gone)
}

/// The groups that hold a twin, in the order given, each open; one not
/// given, as it was before.
pub fn shared_groups(defs: &[TwinDef], given: &[TabGroup], before: &[TabGroup]) -> Vec<TabGroup> {
    let used: HashSet<[u8; 16]> = defs.iter().filter_map(|d| d.group).collect();
    let given_ids: HashSet<[u8; 16]> = given.iter().map(|g| g.id).collect();
    given
        .iter()
        .cloned()
        .chain(before.iter().filter(|g| !given_ids.contains(&g.id)).cloned())
        .filter(|g| used.contains(&g.id))
        .map(|mut group| {
            group.collapsed = false;
            group
        })
        .collect()
}

/// The twins' groups, each folded as this window had it, then the window's
/// own groups that still hold a tab of its own.
pub fn merge(theirs: &[TabGroup], ours: &[TabGroup], holding_local: &HashSet<[u8; 16]>) -> Vec<TabGroup> {
    let mine: HashMap<[u8; 16], &TabGroup> = ours.iter().map(|g| (g.id, g)).collect();
    let mut out: Vec<TabGroup> = theirs
        .iter()
        .map(|group| {
            let mut kept = group.clone();
            if let Some(own) = mine.get(&group.id) {
                kept.collapsed = own.collapsed;
            }
            kept
        })
        .collect();
    let shared: HashSet<[u8; 16]> = out.iter().map(|g| g.id).collect();
    out.extend(ours.iter().filter(|g| !shared.contains(&g.id) && holding_local.contains(&g.id)).cloned());
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn def(id: u64) -> TwinDef {
        TwinDef { id, url: format!("https://{}.example/", id), title: "T".into(), name: None, group: None }
    }

    #[test]
    fn twins_come_in_their_order() {
        let (order, gone) = plan(&[Some(2), Some(1)], &[1, 2], &HashSet::new());
        assert_eq!(order, vec![Place::Kept(1), Place::Kept(0)]);
        assert!(gone.is_empty());
    }

    #[test]
    fn a_tab_said_before_and_gone_is_dropped() {
        let known: HashSet<u64> = [1, 2].into_iter().collect();
        let (order, gone) = plan(&[Some(1), Some(2)], &[1], &known);
        assert_eq!(order, vec![Place::Kept(0)]);
        assert_eq!(gone, vec![1]);
    }

    #[test]
    fn a_twin_never_said_is_made() {
        let (order, _) = plan(&[None], &[7, 8], &HashSet::new());
        assert_eq!(order, vec![Place::Kept(0), Place::Made(0), Place::Made(1)]);
    }

    #[test]
    fn a_second_tab_for_one_twin_goes() {
        let (order, gone) = plan(&[Some(1), Some(1)], &[1], &HashSet::new());
        assert_eq!(order, vec![Place::Kept(0)]);
        assert_eq!(gone, vec![1]);
    }

    #[test]
    fn a_local_tab_follows_the_tab_it_came_after() {
        let (order, _) = plan(&[None, Some(1)], &[1], &HashSet::new());
        assert_eq!(order, vec![Place::Kept(0), Place::Kept(1)]);
    }

    #[test]
    fn shared_groups_only_used_ones_and_open() {
        let group = TabGroup::new([1; 16], "g");
        let mut folded = group.clone();
        folded.collapsed = true;
        let defs = vec![TwinDef { group: Some(group.id), ..def(1) }];
        let before = vec![TabGroup::new([2; 16], "old")];
        let shared = shared_groups(&defs, &[folded], &before);
        assert_eq!(shared.len(), 1);
        assert_eq!(shared[0].id, group.id);
        assert!(!shared[0].collapsed);
    }

    #[test]
    fn merge_keeps_our_fold_and_our_own_groups() {
        let theirs = vec![TabGroup::new([1; 16], "theirs")];
        let mut ours = vec![{ let mut g = TabGroup::new([1; 16], "ours"); g.collapsed = true; g }];
        ours.push(TabGroup::new([2; 16], "local"));
        ours.push(TabGroup::new([3; 16], "not holding"));
        let local: HashSet<[u8; 16]> = [[2u8; 16]].into_iter().collect();
        let merged = merge(&theirs, &ours, &local);
        assert_eq!(merged.len(), 2);
        assert!(merged[0].collapsed);
        assert_eq!(merged[1].id, [2; 16]);
    }
}

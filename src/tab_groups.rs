//! Port of the portable rule in `TabGroups.swift`: how an open group is
//! spaced in the strip. The views are UI files.

use std::collections::BTreeSet;

use crate::tab_group::TabGroup;

/// The air after a band: with the row's gap on either side, 8 more than
/// between two tabs.
pub const AIR: f64 = 8.0;

/// The open groups that something follows in the row: another group, or
/// with `loose_after` the tabs in none. Their bands end with more air than a
/// tab's gap, so a tab after one plainly isn't in it.
pub fn spaced(groups: &[TabGroup], loose_after: bool) -> BTreeSet<[u8; 16]> {
    groups
        .iter()
        .enumerate()
        .filter(|(index, group)| !group.collapsed && (loose_after || *index < groups.len() - 1))
        .map(|(_, group)| group.id)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_open_groups_with_something_after_them() {
        let open = TabGroup::new([1; 16], "a");
        let mut folded = TabGroup::new([2; 16], "b");
        folded.collapsed = true;
        let last = TabGroup::new([3; 16], "c");
        let groups = vec![open.clone(), folded, last.clone()];
        let set = spaced(&groups, false);
        assert!(set.contains(&open.id));
        assert!(!set.contains(&last.id));
        assert_eq!(set.len(), 1);
        let set = spaced(&groups, true);
        assert!(set.contains(&last.id));
        assert_eq!(set.len(), 2);
    }
}

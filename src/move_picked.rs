//! Port of the reorder in `MovePicked.swift`: several tabs moved together are
//! one step back for Cmd-Z. The Browser bookkeeping is not ported.

use std::collections::HashMap;

/// The row as the move left it, put back: each tab where it was, and a tab
/// opened since (not in `row`) keeps its place at the end.
pub fn restored_order(current: &[u64], row: &[u64]) -> Vec<u64> {
    let place: HashMap<u64, usize> = row.iter().enumerate().map(|(at, id)| (*id, at)).collect();
    let mut indexed: Vec<(usize, u64)> = current
        .iter()
        .enumerate()
        .map(|(offset, id)| (place.get(id).copied().unwrap_or(row.len() + offset), *id))
        .collect();
    indexed.sort_by_key(|(at, _)| *at);
    indexed.into_iter().map(|(_, id)| id).collect()
}

/// Cmd-Z undoes the move only while nothing has changed since: the scene is
/// the row, the groups and the folders as compared at the move.
pub fn can_undo(scene_at_move: &[String], scene_now: &[String]) -> bool {
    scene_at_move == scene_now
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_row_goes_back_to_its_places() {
        assert_eq!(restored_order(&[3, 1, 2], &[1, 2, 3]), vec![1, 2, 3]);
        assert_eq!(restored_order(&[2, 1], &[1, 2]), vec![1, 2]);
    }

    #[test]
    fn a_tab_opened_since_stays_at_the_end() {
        assert_eq!(restored_order(&[9, 2, 1], &[1, 2]), vec![1, 2, 9]);
    }

    #[test]
    fn the_undo_is_only_for_the_same_scene() {
        let scene = vec!["s".to_string(), "a/g/f".to_string()];
        assert!(can_undo(&scene, &scene.clone()));
        assert!(!can_undo(&scene, &vec!["s".to_string(), "b/g/f".to_string()]));
    }
}

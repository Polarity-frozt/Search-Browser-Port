//! Port of the rules in `Closing.swift`: tabs that close themselves.
//! The Tab/Browser wiring is not ported; the decisions are.

use std::collections::HashSet;

/// How long a tab is left before it closes, None when tabs never do.
pub fn close_after(chosen: Option<u64>, set: u64) -> Option<u64> {
    let chosen = chosen?;
    Some(if set > 0 { set } else { chosen })
}

/// What keeps a tab open however long it is left, None when nothing.
#[derive(Debug, Default)]
pub struct Staying<'a> {
    pub visible: bool,
    pub twin_on_screen: bool,
    pub pinned: bool,
    pub named: bool,
    pub grouped: bool,
    pub shy: bool,
    pub bench: bool,
    /// Holds nothing and costs nothing; closing the last one closes the window.
    pub blank: bool,
    /// Playing, on a call, downloading, asking something, holding unsent text.
    pub busy: Option<&'a str>,
}

pub fn stays<'a>(s: &Staying<'a>) -> Option<&'a str> {
    if s.visible {
        Some("on screen")
    } else if s.twin_on_screen {
        Some("on screen in another window")
    } else if s.pinned {
        Some("pinned")
    } else if s.named {
        Some("named")
    } else if s.grouped {
        Some("in a group")
    } else if s.shy {
        Some("private")
    } else if s.bench {
        Some("a bench tab")
    } else if s.blank {
        Some("blank")
    } else {
        s.busy
    }
}

/// Every tab left alone past its time: a Split View pair goes whole or not
/// at all. Returns the ids to retire, in order.
pub fn closable(due: &[u64], pairs: &[Vec<u64>]) -> Vec<u64> {
    let going: HashSet<u64> = due.iter().copied().collect();
    let mut taken: HashSet<u64> = HashSet::new();
    let mut out: Vec<u64> = Vec::new();
    for tab in due {
        if taken.contains(tab) {
            continue;
        }
        let pair = pairs.iter().find(|p| p.contains(tab));
        if let Some(pair) = pair {
            if !pair.iter().all(|id| going.contains(id)) {
                continue;
            }
        }
        let together: Vec<u64> = match pair {
            Some(pair) => due.iter().filter(|id| pair.contains(id)).copied().collect(),
            None => vec![*tab],
        };
        for id in together {
            taken.insert(id);
            if !out.contains(&id) {
                out.push(id);
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_set_time_wins_over_the_choice() {
        assert_eq!(close_after(Some(3600), 120), Some(120));
        assert_eq!(close_after(Some(3600), 0), Some(3600));
        assert_eq!(close_after(None, 120), None);
    }

    #[test]
    fn reasons_come_in_the_original_order() {
        let mut s = Staying { pinned: true, shy: true, ..Default::default() };
        assert_eq!(stays(&s), Some("pinned"));
        s.pinned = false;
        assert_eq!(stays(&s), Some("private"));
        s.shy = false;
        assert_eq!(stays(&s), None);
        s.busy = Some("playing");
        assert_eq!(stays(&s), Some("playing"));
        assert_eq!(stays(&Staying { visible: true, busy: Some("playing"), ..Default::default() }), Some("on screen"));
    }

    #[test]
    fn a_split_pair_goes_together_or_not_at_all() {
        assert_eq!(closable(&[1, 2], &[vec![1, 2]]), vec![1, 2]);
        assert_eq!(closable(&[1], &[vec![1, 2]]), Vec::<u64>::new());
        assert_eq!(closable(&[1, 2, 3], &[vec![1, 2]]), vec![1, 2, 3]);
    }

    #[test]
    fn lone_tabs_retire_alone() {
        assert_eq!(closable(&[7], &[]), vec![7]);
        assert_eq!(closable(&[], &[]), Vec::<u64>::new());
    }
}

//! Port of the state in `Player.swift`: what plays in another tab, at the
//! foot of the sidebar. The row view is a UI file.

use std::collections::HashSet;

/// What plays here, paused and remembered. The page sees its media paused,
/// as by its own button.
pub const STILL_JS: &str = r#"
(function () {
  var held = [];
  document.querySelectorAll('audio, video').forEach(function (el) {
    if (el.paused) return;
    held.push(el);
    el.pause();
  });
  window.__officeStilled = held;
  return held.length;
})()
"#;

/// What `STILL_JS` paused, playing again. Whatever the page played again
/// itself, or took out of the page, is left as it is.
pub const AGAIN_JS: &str = r#"
(function () {
  var held = window.__officeStilled || [];
  window.__officeStilled = null;
  held.forEach(function (el) {
    if (!el.paused || !el.isConnected) return;
    var played = el.play();
    if (played && played.catch) played.catch(function () {});
  });
  return held.length;
})()
"#;

/// The player shows only with the tabs down the side, titles and all.
pub fn allowed(shows_player: bool, sidebar: bool, icon_column: bool) -> bool {
    shows_player && sidebar && !icon_column
}

/// The tabs making a sound out of sight, newest first: not the page on
/// screen, nor one out in the floating window or picture in picture.
pub fn playing(
    sounding: &[u64],
    shown: &HashSet<u64>,
    floating: Option<u64>,
    pictured: Option<u64>,
    in_picture_in_picture: impl Fn(u64) -> bool,
) -> Vec<u64> {
    sounding
        .iter()
        .rev()
        .filter(|id| !shown.contains(id))
        .filter(|id| Some(**id) != floating && Some(**id) != pictured)
        .filter(|id| !in_picture_in_picture(**id))
        .copied()
        .collect()
}

/// A tab's sound started or stopped, or the player paused it or let it go.
/// Started, it is the newest; quiet and not paused from the player, it has
/// nothing to show.
pub fn heard(sounding: &mut Vec<u64>, id: u64, noisy: bool, stilled: bool) {
    if noisy {
        if sounding.last() == Some(&id) {
            return;
        }
        sounding.retain(|t| *t != id);
        sounding.push(id);
    } else if !stilled {
        sounding.retain(|t| *t != id);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn started_tabs_are_newest_first_and_unique() {
        let mut sounding = Vec::new();
        heard(&mut sounding, 1, true, false);
        heard(&mut sounding, 2, true, false);
        heard(&mut sounding, 1, true, false);
        assert_eq!(sounding, vec![2, 1]);
    }

    #[test]
    fn quiet_tabs_go_unless_stilled() {
        let mut sounding = vec![1, 2];
        heard(&mut sounding, 2, false, true);
        assert_eq!(sounding, vec![1, 2]);
        heard(&mut sounding, 2, false, false);
        assert_eq!(sounding, vec![1]);
    }

    #[test]
    fn playing_leaves_out_what_has_controls_elsewhere() {
        let sounding = vec![5, 4, 3, 2, 1];
        let shown: HashSet<u64> = [2].into_iter().collect();
        let list = playing(&sounding, &shown, Some(3), Some(4), |id| id == 1);
        assert_eq!(list, vec![5]);
    }

    #[test]
    fn the_player_needs_the_titled_side_column() {
        assert!(allowed(true, true, false));
        assert!(!allowed(false, true, false));
        assert!(!allowed(true, false, false));
        assert!(!allowed(true, true, true));
    }
}

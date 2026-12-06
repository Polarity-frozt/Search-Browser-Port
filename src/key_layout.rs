//! Port of the decision in `KeyLayout.swift`: shortcuts on a keyboard layout
//! that doesn't type Latin letters, or that types other letters under Cmd.
//!
//! The macOS text-input translation (`UCKeyTranslate`, TIS sources) is not
//! ported; the rule over what each layout types is.

/// The key a shortcut is: `typed` lowercased, unless a chord is held on a
/// layout that isn't Latin - then what the key types in the Latin layout
/// paired with it - or Cmd is held on a layout with Cmd keys of its own -
/// then what it types with Cmd.
///
/// `current_is_latin`: None when there is no layout to ask.
pub fn shortcut(
    chord: bool,
    command: bool,
    typed: Option<&str>,
    current_is_latin: Option<bool>,
    latin_types: impl FnOnce() -> Option<String>,
    under_command: Option<String>,
) -> String {
    let fallback = typed.map(str::to_lowercase).unwrap_or_default();
    // Plain typing never asks the system for the layout.
    if !chord {
        return fallback;
    }
    match current_is_latin {
        None => fallback,
        Some(false) => latin_types().map(|t| t.to_lowercase()).unwrap_or(fallback),
        Some(true) => {
            if command {
                if let Some(key) = under_command {
                    return key.to_lowercase();
                }
            }
            fallback
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plain_typing_is_the_event() {
        assert_eq!(shortcut(false, false, Some("W"), Some(false), || Some("ц".into()), None), "w");
        assert_eq!(shortcut(false, false, None, None, || None, None), "");
    }

    #[test]
    fn a_non_latin_layout_reads_the_latin_one() {
        assert_eq!(shortcut(true, true, Some("ц"), Some(false), || Some("W".into()), None), "w");
        assert_eq!(shortcut(true, true, Some("ц"), Some(false), || None, None), "ц");
    }

    #[test]
    fn a_latin_layout_with_cmd_keys_uses_them() {
        assert_eq!(shortcut(true, true, Some("d"), Some(true), || None, Some("H".into())), "h");
        assert_eq!(shortcut(true, true, Some("d"), Some(true), || None, None), "d");
    }

    #[test]
    fn without_command_the_typed_key_stands() {
        assert_eq!(shortcut(true, false, Some("T"), Some(true), || None, Some("X".into())), "t");
    }

    #[test]
    fn no_layout_means_the_event() {
        assert_eq!(shortcut(true, true, Some("T"), None, || Some("x".into()), None), "t");
    }
}

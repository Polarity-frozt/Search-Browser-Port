//! Port of `KeyCombo` in `Shortcuts.swift`: a key and the modifiers held
//! with it, as the menus show it and as the switcher reads it.

#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct Combo {
    /// A lowercased character, or the name of a key that has none:
    /// left, right, up, down, return, delete, space, tab, escape, f1..f12.
    pub key: String,
    pub command: bool,
    pub shift: bool,
    pub option: bool,
    pub control: bool,
}

impl Combo {
    pub fn new(key: &str, command: bool, shift: bool, option: bool, control: bool) -> Combo {
        // Cmd+= is Cmd++ on some keyboards and a key of its own on others:
        // both are kept as "+" with nothing about shift.
        let plus = key == "=" || key == "+";
        Combo {
            key: if plus { "+".into() } else { key.to_lowercase() },
            shift: if plus { false } else { shift },
            command,
            option,
            control,
        }
    }

    pub fn plain(key: &str) -> Combo {
        Combo::new(key, true, false, false, false)
    }

    fn is_function_key(&self) -> bool {
        self.key.len() > 1
            && self.key.starts_with('f')
            && self.key[1..].parse::<u32>().is_ok()
    }

    /// As a menu shows it: control, option, shift, command, then the key.
    pub fn display(&self) -> String {
        let symbols = |key: &str| -> Option<&'static str> {
            Some(match key {
                "left" => "\u{2190}",
                "right" => "\u{2192}",
                "up" => "\u{2191}",
                "down" => "\u{2193}",
                "return" => "\u{21A9}",
                "delete" => "\u{232B}",
                "space" => "Space",
                "tab" => "\u{21E5}",
                "escape" => "\u{238B}",
                _ => return None,
            })
        };
        let mut out = String::new();
        if self.control {
            out.push('\u{2303}');
        }
        if self.option {
            out.push('\u{2325}');
        }
        if self.shift {
            out.push('\u{21E7}');
        }
        if self.command {
            out.push('\u{2318}');
        }
        out.push_str(symbols(&self.key).unwrap_or(&self.key.to_uppercase()));
        out
    }

    /// `combo` pressed against the switcher's `key`: None when it isn't that
    /// key, Some(true) when it is with Shift added (back through the
    /// switcher), Some(false) when it is exactly.
    pub fn recent_switch(combo: &Combo, key: Option<&Combo>) -> Option<bool> {
        let key = key?;
        if combo == key {
            return Some(false);
        }
        let mut unshifted = combo.clone();
        unshifted.shift = false;
        if combo.shift && !key.shift && &unshifted == key {
            Some(true)
        } else {
            None
        }
    }

    /// A key alone, or with only Shift, is typing - never a shortcut.
    pub fn is_usable(&self) -> bool {
        self.command || self.option || self.control || self.is_function_key()
    }

    /// A key the text system uses to move or select, so a command bound to
    /// it stands aside while the caret is in a field.
    pub fn moves_caret(&self) -> bool {
        let arrow = matches!(self.key.as_str(), "left" | "right" | "up" | "down");
        if !arrow || self.control {
            return false;
        }
        (self.command && !self.option) || (self.option && !self.command)
    }

    /// The key that picks the Nth tab: Cmd+N, or Ctrl+N with spaces on Cmd.
    pub fn tab_number(number: u32, spaces_on_command: bool) -> Combo {
        Combo::new(&number.to_string(), !spaces_on_command, false, false, spaces_on_command)
    }

    /// One of the keys that pick a tab by its place.
    pub fn is_tab_number(&self, spaces_on_command: bool) -> bool {
        if self.key.len() != 1 || !('1'..='9').contains(&self.key.chars().next().unwrap()) || self.option || self.shift {
            return false;
        }
        let n: u32 = self.key.parse().unwrap();
        *self == Combo::tab_number(n, spaces_on_command)
    }

    /// macOS's own keys, and the ones Search keeps: never taken from the Mac.
    pub fn is_reserved(&self, spaces_on_command: bool) -> bool {
        let system = [
            Combo::plain("q"),
            Combo::new("q", true, false, true, false),
            Combo::new("q", false, false, false, true),
            Combo::new("q", true, true, false, false),
            Combo::new("q", true, true, true, false),
            Combo::plain("h"),
            Combo::new("h", true, false, true, false),
            Combo::plain("m"),
            Combo::new("m", true, false, true, false),
            Combo::plain("c"),
            Combo::plain("v"),
            Combo::plain("x"),
            Combo::plain("a"),
            Combo::plain("z"),
            Combo::new("z", true, true, false, false),
            Combo::plain("`"),
            Combo::new("`", true, true, false, false),
            Combo::new("f", false, false, false, true),
            Combo::new("space", false, false, false, true),
            Combo::new("space", true, false, true, false),
            Combo::new("space", false, false, true, true),
        ];
        if system.contains(self) || self.key == "escape" {
            return true;
        }
        if self.key == "tab" && (self.command || !(self.control || self.option)) {
            return true;
        }
        self.is_tab_number(spaces_on_command)
    }

    /// Keys an extension never has, wherever Search's own commands are:
    /// closing, and opening a tab or a window, and Spotlight's Cmd+Space.
    pub fn is_browser_only(&self) -> bool {
        [
            Combo::plain("w"),
            Combo::new("w", true, true, false, false),
            Combo::new("w", true, false, true, false),
            Combo::plain("t"),
            Combo::new("t", true, true, false, false),
            Combo::plain("n"),
            Combo::new("n", true, true, false, false),
            Combo::plain("space"),
        ]
        .contains(self)
    }

    /// A space command's Ctrl+N is Cmd+N while Cmd+1..9 switch spaces.
    pub fn default_key(base: &Combo, spaces_section: bool, spaces_on_command: bool) -> Combo {
        if spaces_section && spaces_on_command && base.control {
            let mut key = base.clone();
            key.control = false;
            key.command = true;
            return key;
        }
        base.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_plus_key_is_normalised() {
        assert_eq!(Combo::new("=", true, true, false, false), Combo::new("+", true, false, false, false));
        assert_eq!(Combo::new("W", false, false, false, false).key, "w");
    }

    #[test]
    fn display_follows_menu_order() {
        let combo = Combo::new("t", true, true, true, true);
        assert_eq!(combo.display(), "\u{2303}\u{2325}\u{21E7}\u{2318}T");
        assert_eq!(Combo::plain("left").display(), "\u{2318}\u{2190}");
        assert_eq!(Combo::plain("space").display(), "\u{2318}Space");
    }

    #[test]
    fn the_switcher_reads_shift_as_back() {
        let key = Combo::plain("t");
        assert_eq!(Combo::recent_switch(&key, Some(&key)), Some(false));
        let shifted = Combo::new("t", true, true, false, false);
        assert_eq!(Combo::recent_switch(&shifted, Some(&key)), Some(true));
        assert_eq!(Combo::recent_switch(&Combo::plain("x"), Some(&key)), None);
        assert_eq!(Combo::recent_switch(&key, None), None);
    }

    #[test]
    fn typing_is_no_shortcut_but_function_keys_are() {
        assert!(!Combo::new("a", false, true, false, false).is_usable());
        assert!(Combo::new("a", false, false, false, true).is_usable());
        assert!(Combo::new("f5", false, false, false, false).is_usable());
        assert!(!Combo::new("f", false, false, false, false).is_usable());
    }

    #[test]
    fn caret_keys_stand_aside_in_fields() {
        assert!(Combo::plain("left").moves_caret());
        assert!(Combo::new("right", false, false, true, false).moves_caret());
        assert!(!Combo::new("left", false, false, false, true).moves_caret());
        assert!(!Combo::plain("t").moves_caret());
    }

    #[test]
    fn reserved_keys_are_the_macs() {
        assert!(Combo::plain("q").is_reserved(false));
        assert!(Combo::plain("c").is_reserved(false));
        assert!(Combo::plain("escape").is_reserved(false));
        assert!(Combo::plain("tab").is_reserved(false));
        assert!(!Combo::new("tab", false, false, false, true).is_reserved(false)); // Ctrl+Tab is the switcher's
        assert!(!Combo::plain("k").is_reserved(false));
    }

    #[test]
    fn tab_numbers_swap_with_the_spaces_rule() {
        assert!(Combo::plain("3").is_reserved(false));
        assert!(Combo::plain("3").is_tab_number(false));
        assert!(!Combo::plain("3").is_tab_number(true));
        assert!(Combo::new("3", false, false, false, true).is_tab_number(true));
        assert!(!Combo::new("0", false, false, false, true).is_tab_number(true));
    }

    #[test]
    fn extensions_never_get_the_browser_keys() {
        assert!(Combo::plain("w").is_browser_only());
        assert!(Combo::plain("t").is_browser_only());
        assert!(Combo::plain("n").is_browser_only());
        assert!(Combo::plain("space").is_browser_only());
        assert!(!Combo::plain("k").is_browser_only());
    }

    #[test]
    fn space_commands_follow_the_swap() {
        let base = Combo::new("1", false, false, false, true);
        assert_eq!(Combo::default_key(&base, true, true), Combo::plain("1"));
        assert_eq!(Combo::default_key(&base, true, false), base);
        assert_eq!(Combo::default_key(&base, false, true), base);
    }
}

//! Port of the logic in `TabShortcutHint.swift` (a SwiftUI view): the
//! accessibility label read for a tab's shortcut number.

/// "Control 3" when a space's number is on the other key, "Command 3"
/// otherwise.
pub fn accessibility_label(number: u32, space: bool, spaces_on_command: bool) -> String {
    let modifier = if spaces_on_command != space { "Control" } else { "Command" };
    format!("{} {}", modifier, number)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn modifier_follows_the_space_rule() {
        assert_eq!(accessibility_label(3, false, false), "Command 3");
        assert_eq!(accessibility_label(3, true, false), "Control 3");
        assert_eq!(accessibility_label(3, false, true), "Control 3");
        assert_eq!(accessibility_label(3, true, true), "Command 3");
    }
}

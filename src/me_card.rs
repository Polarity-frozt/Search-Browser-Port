//! Port of the portable part of `MeCard.swift`: the number a `tel-national`
//! box gets. Contacts itself (CNContact) is macOS-only.

/// The number without its country code, for a box that asks for it so:
/// "+1 555 0100" is "555 0100". A number written with no space after the
/// code is left whole.
pub fn national(phone: &str) -> String {
    let trimmed = phone.trim_start();
    let Some(rest) = trimmed.strip_prefix('+') else { return phone.to_string() };
    let digits = rest.chars().take_while(|c| c.is_ascii_digit()).count();
    if digits == 0 || digits > 3 {
        return phone.to_string();
    }
    let after = &rest[digits..];
    match after.chars().next() {
        Some(c) if c == ' ' || c == '.' || c == '-' => after[1..].trim_start().to_string(),
        _ => phone.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_country_code_goes_when_a_separator_follows() {
        assert_eq!(national("+1 555 0100"), "555 0100");
        assert_eq!(national("+44 20 7946 0958"), "20 7946 0958");
        assert_eq!(national(" +1-555-0100"), "555-0100");
        assert_eq!(national("+1.555.0100"), "555.0100");
    }

    #[test]
    fn numbers_without_a_separator_are_left_whole() {
        assert_eq!(national("+15550100"), "+15550100");
        assert_eq!(national("555 0100"), "555 0100");
        assert_eq!(national("+1234 555"), "+1234 555");
        assert_eq!(national("+"), "+");
        assert_eq!(national(""), "");
    }
}

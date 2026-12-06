//! Port of the portable logic in `Scripting.swift`: which profile a script
//! means, and the address a script may see.

/// A profile, as the list knows it: its id and its name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Profile {
    pub id: String,
    pub name: String,
}

/// What a script set the profile to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProfileValue {
    /// A profile it got, by its place in the list.
    Given(usize),
    Text(String),
}

/// The profile a script means: the id first, then the name as typed, then in
/// any case. None when it isn't there.
pub fn profile_id(value: &ProfileValue, profiles: &[Profile]) -> Option<usize> {
    match value {
        ProfileValue::Given(index) => {
            if *index < profiles.len() {
                Some(*index)
            } else {
                None
            }
        }
        ProfileValue::Text(text) => {
            let text = text.trim();
            if text.is_empty() {
                return None;
            }
            if looks_like_uuid(text) {
                if let Some(index) = profiles.iter().position(|p| p.id.eq_ignore_ascii_case(text)) {
                    return Some(index);
                }
            }
            profiles
                .iter()
                .position(|p| p.name == text)
                .or_else(|| profiles.iter().position(|p| p.name.to_lowercase() == text.to_lowercase()))
        }
    }
}

fn looks_like_uuid(text: &str) -> bool {
    let bytes = text.as_bytes();
    if bytes.len() != 36 {
        return false;
    }
    for (i, b) in bytes.iter().enumerate() {
        let dash = matches!(i, 8 | 13 | 18 | 23);
        if dash != (*b == b'-') {
            return false;
        }
        if !dash && !b.is_ascii_hexdigit() {
            return false;
        }
    }
    true
}

/// The page's address as a script sees it: never a name or password written
/// into it (`user:password@`).
pub fn script_url(page: &str) -> String {
    let Some(scheme_end) = page.find("://") else { return page.to_string() };
    let after = scheme_end + 3;
    let authority_end = page[after..].find(['/', '?', '#']).map(|i| after + i).unwrap_or(page.len());
    let authority = &page[after..authority_end];
    match authority.rfind('@') {
        Some(at) => format!("{}{}", &page[..after], &page[after + at + 1..]),
        None => page.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn list() -> Vec<Profile> {
        vec![
            Profile { id: "AAAAAAAA-0000-0000-0000-000000000000".into(), name: "Personal".into() },
            Profile { id: "BBBBBBBB-0000-0000-0000-000000000000".into(), name: "Work".into() },
        ]
    }

    #[test]
    fn a_profile_got_by_place_must_exist() {
        assert_eq!(profile_id(&ProfileValue::Given(1), &list()), Some(1));
        assert_eq!(profile_id(&ProfileValue::Given(2), &list()), None);
    }

    #[test]
    fn text_is_the_id_first_then_the_name() {
        let profiles = list();
        assert_eq!(profile_id(&ProfileValue::Text("bbbbbbbb-0000-0000-0000-000000000000".into()), &profiles), Some(1));
        assert_eq!(profile_id(&ProfileValue::Text("Work".into()), &profiles), Some(1));
        assert_eq!(profile_id(&ProfileValue::Text("work".into()), &profiles), Some(1));
        assert_eq!(profile_id(&ProfileValue::Text(" Nope ".into()), &profiles), None);
        assert_eq!(profile_id(&ProfileValue::Text("  ".into()), &profiles), None);
    }

    #[test]
    fn a_name_that_looks_like_a_uuid_still_matches_by_name() {
        let profiles = vec![Profile { id: "CCCCCCCC-0000-0000-0000-000000000000".into(), name: "deadbeef-0000-0000-0000-000000000000".into() }];
        assert_eq!(profile_id(&ProfileValue::Text("deadbeef-0000-0000-0000-000000000000".into()), &profiles), Some(0));
    }

    #[test]
    fn addresses_go_out_without_their_password() {
        assert_eq!(script_url("https://me:secret@example.com/a"), "https://example.com/a");
        assert_eq!(script_url("https://example.com/a"), "https://example.com/a");
        assert_eq!(script_url("about:blank"), "about:blank");
    }
}

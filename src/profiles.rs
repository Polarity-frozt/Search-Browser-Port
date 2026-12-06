//! Port of the list logic in `Profiles.swift`: whole separate browsers in
//! one app. The WebKit stores and the JSON file are not ported.

/// Personal's fixed id: everything there was before profiles.
pub const PERSONAL_ID: &str = "00000000-0000-0000-0000-0000000000A1";
/// Personal's first space (the original's fixed id).
pub const FIRST_SPACE_ID: &str = "00000000-0000-0000-0000-0000000000A2";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Profile {
    pub id: String,
    pub name: String,
    /// Its first space: what a window of the profile shows with spaces off.
    pub home: String,
    /// Where its downloads land, when not Personal's folder.
    pub downloads: Option<String>,
}

impl Profile {
    pub fn personal() -> Profile {
        Profile { id: PERSONAL_ID.into(), name: "Personal".into(), home: FIRST_SPACE_ID.into(), downloads: None }
    }

    pub fn is_personal(&self) -> bool {
        self.id == PERSONAL_ID
    }
}

/// The list read back from the file: Personal always there, once, where it
/// was moved to; a file without it has it first.
pub fn read_from(saved: &[Profile]) -> Vec<Profile> {
    let personal = saved
        .iter()
        .find(|p| p.is_personal())
        .map(|p| Profile { id: PERSONAL_ID.into(), name: p.name.clone(), home: p.home.clone(), downloads: None })
        .unwrap_or_else(Profile::personal);
    let others: Vec<Profile> = saved.iter().filter(|p| !p.is_personal()).cloned().collect();
    let Some(at) = saved.iter().position(|p| p.is_personal()) else {
        let mut list = vec![personal];
        list.extend(others);
        return list;
    };
    let before = saved[..at].iter().filter(|p| !p.is_personal()).count();
    let mut list = others;
    let at = before.min(list.len());
    list.insert(at, personal);
    list
}

/// A list with only Personal, named as it always was, is no file at all.
pub fn needs_file(list: &[Profile]) -> bool {
    !(list.len() == 1 && list[0] == Profile::personal())
}

/// More than one: only then does anything about profiles show.
pub fn several(list: &[Profile]) -> bool {
    list.len() > 1
}

/// A profile by its id, Personal when it isn't there.
pub fn profile<'a>(list: &'a [Profile], id: &str) -> &'a Profile {
    match list.iter().find(|p| p.id == id) {
        Some(found) => found,
        None => list.first().unwrap_or_else(|| {
            static PERSONAL: std::sync::OnceLock<Profile> = std::sync::OnceLock::new();
            PERSONAL.get_or_init(Profile::personal)
        }),
    }
}

/// A new profile at the end, made from an id and its first space.
pub fn add(list: &mut Vec<Profile>, id: impl Into<String>, name: impl Into<String>, home: impl Into<String>) {
    list.push(Profile { id: id.into(), name: name.into(), home: home.into(), downloads: None });
}

/// A profile's own downloads folder, or None to go back to Personal's.
pub fn set_downloads(list: &mut [Profile], id: &str, folder: Option<String>) {
    if id == PERSONAL_ID {
        return;
    }
    if let Some(profile) = list.iter_mut().find(|p| p.id == id) {
        profile.downloads = folder;
    }
}

/// Renames, if the name is not blank.
pub fn rename(list: &mut [Profile], id: &str, name: &str) {
    let name = name.trim();
    if name.is_empty() {
        return;
    }
    if let Some(profile) = list.iter_mut().find(|p| p.id == id) {
        profile.name = name.to_string();
    }
}

/// One place to the left (-1) or right (1).
pub fn move_by(list: &mut [Profile], id: &str, step: isize) {
    let Some(at) = list.iter().position(|p| p.id == id) else { return };
    let to = at as isize + step;
    if to >= 0 && (to as usize) < list.len() {
        list.swap(at, to as usize);
    }
}

/// Its home deleted: the space that takes its place.
pub fn rehome(list: &mut [Profile], id: &str, space: &str) {
    if let Some(profile) = list.iter_mut().find(|p| p.id == id) {
        if profile.home != space {
            profile.home = space.to_string();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn personal_is_always_there_and_once() {
        let list = read_from(&[]);
        assert_eq!(list, vec![Profile::personal()]);
        let list = read_from(&[Profile::personal(), Profile::personal()]);
        assert_eq!(list.iter().filter(|p| p.is_personal()).count(), 1);
    }

    #[test]
    fn personal_keeps_the_place_it_was_moved_to() {
        let one = Profile { id: "1".into(), name: "Work".into(), home: "s1".into(), downloads: None };
        let two = Profile { id: "2".into(), name: "Play".into(), home: "s2".into(), downloads: None };
        let saved = vec![one.clone(), Profile::personal(), two.clone()];
        let list = read_from(&saved);
        assert_eq!(list.iter().map(|p| p.id.as_str()).collect::<Vec<_>>(), vec!["1", PERSONAL_ID, "2"]);
    }

    #[test]
    fn a_lone_personal_needs_no_file() {
        assert!(!needs_file(&[Profile::personal()]));
        assert!(needs_file(&[Profile::personal(), Profile { id: "1".into(), name: "W".into(), home: "s".into(), downloads: None }]));
        assert!(needs_file(&[Profile { name: "Mine".into(), ..Profile::personal() }]));
    }

    #[test]
    fn adding_renaming_and_moving() {
        let mut list = vec![Profile::personal()];
        add(&mut list, "1", "Work", "s1");
        assert!(several(&list));
        rename(&mut list, "1", "  Office  ");
        assert_eq!(list[1].name, "Office");
        rename(&mut list, "1", "   ");
        assert_eq!(list[1].name, "Office");
        move_by(&mut list, "1", -1);
        assert_eq!(list[0].id, "1");
        move_by(&mut list, "1", -1); // no further
        assert_eq!(list[0].id, "1");
    }

    #[test]
    fn downloads_are_never_personals() {
        let mut list = vec![Profile::personal()];
        set_downloads(&mut list, PERSONAL_ID, Some("C:/x".into()));
        assert_eq!(list[0].downloads, None);
        add(&mut list, "1", "W", "s");
        set_downloads(&mut list, "1", Some("C:/y".into()));
        assert_eq!(list[1].downloads.as_deref(), Some("C:/y"));
    }

    #[test]
    fn rehome_only_when_different() {
        let mut list = vec![Profile::personal()];
        rehome(&mut list, PERSONAL_ID, "new-space");
        assert_eq!(list[0].home, "new-space");
        rehome(&mut list, PERSONAL_ID, "new-space");
        assert_eq!(list[0].home, "new-space");
    }

    #[test]
    fn looking_up_falls_back_to_personal() {
        let list = read_from(&[]);
        assert!(profile(&list, "missing").is_personal());
    }
}

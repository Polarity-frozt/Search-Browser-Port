//! Port of `TabGroup.swift`: a named section of ordinary tabs in one
//! space's tab layout.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TabGroup {
    pub id: [u8; 16],
    pub name: String,
    pub collapsed: bool,
    pub colour: Option<i32>,
}

impl TabGroup {
    pub fn new(id: [u8; 16], name: impl Into<String>) -> Self {
        TabGroup { id, name: name.into(), collapsed: false, colour: None }
    }

    /// The saved form: a group saved without its folded state is an open
    /// one, and a missing colour is none.
    pub fn from_saved(id: [u8; 16], name: impl Into<String>, collapsed: Option<bool>, colour: Option<i32>) -> Self {
        TabGroup { id, name: name.into(), collapsed: collapsed.unwrap_or(false), colour }
    }

    /// The number an extension knows the group by, as Chrome numbers its
    /// groups. Taken from the identifier, so it stays the same for as long
    /// as the group lasts.
    pub fn number(id: &[u8; 16]) -> u32 {
        let n = ((id[0] as u32 & 0x7F) << 24) | ((id[1] as u32) << 16) | ((id[2] as u32) << 8) | id[3] as u32;
        if n == 0 { 1 } else { n }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn saved_group_without_state_is_open() {
        let group = TabGroup::from_saved([9; 16], "g", None, None);
        assert!(!group.collapsed);
        assert_eq!(group.colour, None);
    }

    #[test]
    fn number_is_from_the_first_bytes() {
        let mut id = [0u8; 16];
        id[0] = 0x7F;
        id[1] = 0x10;
        id[2] = 0x20;
        id[3] = 0x30;
        assert_eq!(TabGroup::number(&id), 0x7F10_2030);
    }

    #[test]
    fn zero_number_becomes_one() {
        assert_eq!(TabGroup::number(&[0; 16]), 1);
    }
}

//! Port of `Pins.swift`: pinned tabs are the same in every window.
//!
//! The shared state and its file are stubbed for now; the pure list
//! functions are ported as they are.

#[derive(Debug, Clone, PartialEq)]
pub struct PinDef {
    pub id: [u8; 16],
    pub letter: String,
    /// The page it was pinned at.
    pub home: String,
    pub title: String,
    pub name: Option<String>,
    /// A row, not a square. None rather than false, so the file is written
    /// as it always was when nothing is a row.
    pub listed: Option<bool>,
    /// The folder among the pinned rows that holds it.
    pub folder: Option<[u8; 16]>,
    /// The Split View it was pinned in.
    pub pair: Option<[u8; 16]>,
    /// The title is the pin's own.
    pub titled: Option<bool>,
}

impl PinDef {
    pub fn new(id: [u8; 16], letter: impl Into<String>, home: impl Into<String>, title: impl Into<String>) -> Self {
        PinDef {
            id,
            letter: letter.into(),
            home: home.into(),
            title: title.into(),
            name: None,
            listed: None,
            folder: None,
            pair: None,
            titled: None,
        }
    }
}

/// A space's own pin, shown by every space from now on: at the end of the
/// shared ones. Folders are a space's own: a shared pin is in none.
pub fn share(id: [u8; 16], own: &[PinDef], shared: &[PinDef]) -> (Vec<PinDef>, Vec<PinDef>) {
    let Some(mut pin) = own.iter().find(|p| p.id == id).cloned() else {
        return (own.to_vec(), shared.to_vec());
    };
    pin.folder = None;
    (own.iter().filter(|p| p.id != id).cloned().collect(), [shared, &[pin]].concat())
}

/// A shared pin kept by one space only: first among its own.
pub fn unshare(id: [u8; 16], own: &[PinDef], shared: &[PinDef]) -> (Vec<PinDef>, Vec<PinDef>) {
    let Some(pin) = shared.iter().find(|p| p.id == id).cloned() else {
        return (own.to_vec(), shared.to_vec());
    };
    let mut first = vec![pin];
    first.extend_from_slice(own);
    (first, shared.iter().filter(|p| p.id != id).cloned().collect())
}

/// A row's pins, as the row has them, into the space's own and the shared
/// ones, each in the row's order.
pub fn split(defs: &[PinDef], shared_ids: &[[u8; 16]]) -> (Vec<PinDef>, Vec<PinDef>) {
    (
        defs.iter().filter(|d| !shared_ids.contains(&d.id)).cloned().collect(),
        defs.iter().filter(|d| shared_ids.contains(&d.id)).cloned().collect(),
    )
}

/// What a space's row holds: the shared pins, then its own, while the
/// shared ones show; its own alone otherwise.
pub fn row(own: &[PinDef], shared: &[PinDef], showing: bool) -> Vec<PinDef> {
    if !showing {
        return own.to_vec();
    }
    let shared_ids: Vec<[u8; 16]> = shared.iter().map(|p| p.id).collect();
    let mut out = shared.to_vec();
    out.extend(own.iter().filter(|p| !shared_ids.contains(&p.id)).cloned());
    out
}

/// What a row's shared pins say the shared list now is: nothing while they
/// don't show, and nothing from a row that holds none.
pub fn shared_to_write(row_shared: &[PinDef], showing: bool) -> Option<Vec<PinDef>> {
    if showing && !row_shared.is_empty() {
        Some(row_shared.to_vec())
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pin(id: u8) -> PinDef {
        PinDef::new([id; 16], ((b'a' + id) as char).to_string(), format!("https://{}.example/", id), "T")
    }

    #[test]
    fn share_moves_to_the_end_and_clears_folder() {
        let mut one = pin(1);
        one.folder = Some([9; 16]);
        let (own, shared) = share(one.id, &[one.clone(), pin(2)], &[pin(3)]);
        assert_eq!(own.len(), 1);
        assert_eq!(shared.len(), 2);
        assert_eq!(shared[1].id, one.id);
        assert_eq!(shared[1].folder, None);
    }

    #[test]
    fn unshare_puts_it_first() {
        let (own, shared) = unshare(pin(3).id, &[pin(1)], &[pin(2), pin(3)]);
        assert_eq!(own[0].id, pin(3).id);
        assert_eq!(own.len(), 2);
        assert_eq!(shared.len(), 1);
    }

    #[test]
    fn split_keeps_order() {
        let ids = [[2u8; 16]];
        let (own, shared) = split(&[pin(1), pin(2), pin(3)], &ids);
        assert_eq!(own.iter().map(|p| p.id).collect::<Vec<_>>(), vec![pin(1).id, pin(3).id]);
        assert_eq!(shared.iter().map(|p| p.id).collect::<Vec<_>>(), vec![pin(2).id]);
    }

    #[test]
    fn row_leads_with_shared_and_hides_duplicates() {
        let row_pins = row(&[pin(1), pin(2)], &[pin(2), pin(3)], true);
        assert_eq!(row_pins.iter().map(|p| p.id).collect::<Vec<_>>(), vec![pin(2).id, pin(3).id, pin(1).id]);
        assert_eq!(row(&[pin(1)], &[pin(2)], false), vec![pin(1)]);
    }

    #[test]
    fn shared_is_written_only_from_a_showing_row_that_has_some() {
        assert_eq!(shared_to_write(&[pin(1)], true), Some(vec![pin(1)]));
        assert_eq!(shared_to_write(&[pin(1)], false), None);
        assert_eq!(shared_to_write(&[], true), None);
    }
}

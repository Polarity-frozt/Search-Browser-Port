//! Port of the address reading in `StoreRelay.swift`: what gets installed is
//! read from the tab's own address, never from anything the page says.

/// The extension id in a Chrome Web Store page's path: `/detail/<id>` or
/// `/detail/<name>/<id>`, where an id is 32 letters from a to p.
pub fn page_id(path: &str) -> Option<String> {
    let at = path.find("/detail/")? + "/detail/".len();
    let parts: Vec<&str> = path[at..].split('/').filter(|s| !s.is_empty()).collect();
    let id = if parts.len() >= 2 { parts[1] } else { *parts.first()? };
    if id.len() == 32 && id.chars().all(|c| ('a'..='p').contains(&c)) {
        Some(id.to_string())
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ID: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";

    #[test]
    fn reads_both_shapes_of_detail_page() {
        assert_eq!(page_id(&format!("/detail/{}", ID)), Some(ID.into()));
        assert_eq!(page_id(&format!("/detail/Some-Name/{}", ID)), Some(ID.into()));
    }

    #[test]
    fn refuses_anything_else() {
        assert_eq!(page_id("/category/extensions"), None);
        assert_eq!(page_id(&format!("/detail/{}z", ID)), None);
        assert_eq!(page_id("/detail/q"), None);
        assert_eq!(page_id("/detail/qqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqq"), None); // q is past p
    }
}

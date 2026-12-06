//! Port of the keeping in `ExtensionOptionalGrants.swift`: what an extension
//! was given later, kept until it is given back or the extension is removed.
//! The WebKit context is not ported; the store is a map.

use std::collections::{BTreeSet, HashMap};

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Kept {
    pub permissions: Vec<String>,
    pub origins: Vec<String>,
}

pub fn key(id: &str) -> String {
    format!("extensions.optional.{}", id)
}

pub fn kept(store: &HashMap<String, Kept>, id: &str) -> Kept {
    store.get(&key(id)).cloned().unwrap_or_default()
}

/// Saved sorted; an empty grant is removed.
pub fn save(store: &mut HashMap<String, Kept>, id: &str, mut kept: Kept) {
    kept.permissions.sort();
    kept.origins.sort();
    if kept.permissions.is_empty() && kept.origins.is_empty() {
        store.remove(&key(id));
    } else {
        store.insert(key(id), kept);
    }
}

pub fn forget(store: &mut HashMap<String, Kept>, id: &str) {
    store.remove(&key(id));
}

/// Permissions the manifest names as optional and doesn't require.
pub fn optional_only(names: &[String], required: &BTreeSet<String>, optional: &BTreeSet<String>) -> Vec<String> {
    names
        .iter()
        .filter(|n| optional.contains(*n) && !required.contains(*n))
        .cloned()
        .collect()
}

/// "Runs on" narrowed: the sites it was given are struck off, loaded or
/// not, so going back to All sites doesn't bring an older yes back.
pub fn forget_sites(store: &mut HashMap<String, Kept>, id: &str) {
    let mut saved = kept(store, id);
    if saved.origins.is_empty() {
        return;
    }
    saved.origins = Vec::new();
    save(store, id, saved);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn set(items: &[&str]) -> BTreeSet<String> {
        items.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn only_optional_and_not_required() {
        let names = vec!["scripting".to_string(), "tabs".to_string(), "alarms".to_string()];
        let got = optional_only(&names, &set(&["tabs"]), &set(&["scripting", "tabs"]));
        assert_eq!(got, vec!["scripting".to_string()]);
    }

    #[test]
    fn an_empty_grant_is_removed() {
        let mut store = HashMap::new();
        save(&mut store, "ext", Kept { permissions: vec!["b".into(), "a".into()], origins: vec![] });
        assert_eq!(kept(&store, "ext").permissions, vec!["a", "b"]);
        save(&mut store, "ext", Kept::default());
        assert!(store.is_empty());
    }

    #[test]
    fn forgetting_sites_keeps_permissions() {
        let mut store = HashMap::new();
        save(&mut store, "ext", Kept { permissions: vec!["p".into()], origins: vec!["https://x/*".into()] });
        forget_sites(&mut store, "ext");
        assert_eq!(kept(&store, "ext").permissions, vec!["p"]);
        assert!(kept(&store, "ext").origins.is_empty());
    }

    #[test]
    fn forget_drops_everything() {
        let mut store = HashMap::new();
        save(&mut store, "ext", Kept { permissions: vec!["p".into()], origins: vec![] });
        forget(&mut store, "ext");
        assert_eq!(kept(&store, "ext"), Kept::default());
    }
}

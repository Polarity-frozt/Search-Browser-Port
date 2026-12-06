//! Port of the logic in `AppSites.swift`: a site you let open an app without
//! asking. What is kept is a pair - the site's registrable domain and the
//! app's id - and nothing wider.

use std::collections::{BTreeMap, BTreeSet};

use crate::registrable;

/// https, or this PC itself (a page served here is as trustworthy as https).
pub fn secure(scheme: Option<&str>, host: Option<&str>) -> bool {
    match scheme.map(str::to_lowercase).as_deref() {
        Some("https") => true,
        Some("http") => {
            let host = host
                .unwrap_or("")
                .to_lowercase()
                .trim_matches(|c| c == '[' || c == ']')
                .to_string();
            ["localhost", "127.0.0.1", "::1"].contains(&host.as_str())
        }
        _ => false,
    }
}

/// The site a question is kept for, or None: the page on https, and the
/// frame asking from that same site on https too.
pub fn site(
    top: Option<(&str, &str)>,
    frame_scheme: Option<&str>,
    frame_host: Option<&str>,
    is_suffix: &dyn Fn(&str) -> bool,
) -> Option<String> {
    let (top_scheme, top_host) = top?;
    if !secure(Some(top_scheme), Some(top_host)) || !secure(frame_scheme, frame_host) {
        return None;
    }
    let site = registrable::domain_of(top_host, Some(is_suffix));
    let asker = registrable::domain_of(&frame_host?.to_lowercase(), Some(is_suffix));
    if asker == site {
        Some(site)
    } else {
        None
    }
}

/// Whether `site` may open the app `app` without the question.
pub fn allows(kept: &BTreeMap<String, BTreeSet<String>>, site: Option<&str>, app: Option<&str>) -> bool {
    match (site, app) {
        (Some(site), Some(app)) => kept.get(site).map(|apps| apps.contains(app)).unwrap_or(false),
        _ => false,
    }
}

/// The two lists a tab's page answers to: the saved one and, in a private
/// tab, the tab's own.
pub fn merged(
    saved: &BTreeMap<String, BTreeSet<String>>,
    own: &BTreeMap<String, BTreeSet<String>>,
) -> BTreeMap<String, BTreeSet<String>> {
    let mut out = saved.clone();
    for (site, apps) in own {
        out.entry(site.clone()).or_default().extend(apps.iter().cloned());
    }
    out
}

/// The box's words: for good, or, in a private tab, for the tab.
pub fn offer(site: &str, app: &str, shy: bool) -> String {
    if shy {
        format!("Allow {} to open {} in this tab", site, app)
    } else {
        format!("Always allow {} to open {}", site, app)
    }
}

pub fn adding(
    app: &str,
    site: &str,
    kept: &BTreeMap<String, BTreeSet<String>>,
) -> BTreeMap<String, BTreeSet<String>> {
    let mut kept = kept.clone();
    kept.entry(site.to_string()).or_default().insert(app.to_string());
    kept
}

pub fn removing(
    app: &str,
    site: &str,
    kept: &BTreeMap<String, BTreeSet<String>>,
) -> BTreeMap<String, BTreeSet<String>> {
    let mut kept = kept.clone();
    if let Some(apps) = kept.get_mut(site) {
        apps.remove(app);
        if apps.is_empty() {
            kept.remove(site);
        }
    }
    kept
}

#[cfg(test)]
mod tests {
    use super::*;

    fn suffix(s: &str) -> bool {
        matches!(s, "com" | "org" | "us" | "co.uk")
    }

    fn set(items: &[&str]) -> BTreeSet<String> {
        items.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn only_https_pages_of_the_same_site_get_an_allowance() {
        let allow = Some("zoom.us");
        assert_eq!(site(allow.map(|_| ("https", "zoom.us")), Some("https"), Some("zoom.us"), &suffix), Some("zoom.us".into()));
        assert_eq!(site(Some(("https", "meet.google.com")), Some("https"), Some("zoom.us"), &suffix), None);
        assert_eq!(site(Some(("http", "example.com")), Some("https"), Some("example.com"), &suffix), None);
        assert_eq!(site(Some(("https", "localhost")), Some("https"), Some("localhost"), &suffix), Some("localhost".into()));
    }

    #[test]
    fn subdomains_share_the_registrable_site() {
        assert_eq!(site(Some(("https", "www.zoom.us")), Some("https"), Some("api.zoom.us"), &suffix), Some("zoom.us".into()));
    }

    #[test]
    fn allows_needs_both_the_site_and_the_app() {
        let kept = adding("us.zoom.xos", "zoom.us", &BTreeMap::new());
        assert!(allows(&kept, Some("zoom.us"), Some("us.zoom.xos")));
        assert!(!allows(&kept, Some("zoom.us"), Some("other")));
        assert!(!allows(&kept, None, Some("us.zoom.xos")));
    }

    #[test]
    fn merged_unions_the_lists() {
        let saved = adding("a", "s", &BTreeMap::new());
        let own = adding("b", "s", &BTreeMap::new());
        let both = merged(&saved, &own);
        assert_eq!(both["s"], set(&["a", "b"]));
    }

    #[test]
    fn removing_the_last_app_drops_the_site() {
        let kept = adding("a", "s", &BTreeMap::new());
        assert!(removing("a", "s", &kept).is_empty());
        assert_eq!(removing("x", "s", &kept), kept);
    }

    #[test]
    fn offer_says_for_good_or_for_the_tab() {
        assert_eq!(offer("zoom.us", "Zoom", false), "Always allow zoom.us to open Zoom");
        assert_eq!(offer("zoom.us", "Zoom", true), "Allow zoom.us to open Zoom in this tab");
    }
}

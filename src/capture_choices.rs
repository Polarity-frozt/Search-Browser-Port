//! Port of `CaptureChoices.swift`: the existing answers to camera,
//! microphone, location and notification requests, kept per kind.

use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Camera,
    Microphone,
    CameraAndMicrophone,
    Location,
    Notifications,
}

impl Kind {
    pub const ALL: [Kind; 5] = [
        Kind::Camera,
        Kind::Microphone,
        Kind::CameraAndMicrophone,
        Kind::Location,
        Kind::Notifications,
    ];

    /// WKMediaCaptureType's raw values: camera, microphone, both.
    pub fn suffix(&self) -> &'static str {
        match self {
            Kind::Camera => "0",
            Kind::Microphone => "1",
            Kind::CameraAndMicrophone => "2",
            Kind::Location => "location",
            Kind::Notifications => "notifications",
        }
    }

    pub fn media(&self) -> bool {
        matches!(self, Kind::Camera | Kind::Microphone | Kind::CameraAndMicrophone)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Choice {
    Ask,
    Allow,
    Refuse,
    Different,
}

/// Media requests historically used WebKit's port, which can include a
/// default port. Both spellings are preserved when a choice is edited.
pub fn keys(kind: Kind, origin: &str) -> Vec<String> {
    let original = format!("capture.{}|{}", origin, kind.suffix());
    if !kind.media() {
        return vec![original];
    }
    let Some((scheme, host, port)) = split_origin(origin) else {
        return vec![original];
    };
    if !(scheme == "https" || scheme == "http") {
        return vec![original];
    }
    let standard = if scheme == "https" { 443 } else { 80 };
    if port.is_some() && port != Some(standard) {
        return vec![original];
    }
    vec![
        format!("capture.{}://{}|{}", scheme, host, kind.suffix()),
        format!("capture.{}://{}:{}|{}", scheme, host, standard, kind.suffix()),
    ]
}

fn split_origin(origin: &str) -> Option<(String, String, Option<u16>)> {
    let (scheme, rest) = origin.split_once("://")?;
    let authority = rest.split('/').next().unwrap_or(rest);
    let (host, port) = match authority.rsplit_once(':') {
        Some((h, p)) if !p.is_empty() && p.chars().all(|c| c.is_ascii_digit()) => {
            (h.to_string(), p.parse().ok())
        }
        _ => (authority.to_string(), None),
    };
    Some((scheme.to_lowercase(), host, port))
}

pub fn has_refusal(kind: Kind, origin: &str, settings: &HashMap<String, bool>) -> bool {
    keys(kind, origin).iter().any(|k| settings.get(k) == Some(&false))
}

/// Default-port spellings name the same origin; a refusal wins conflicts.
pub fn media_decision(kind: Kind, origin: &str, settings: &HashMap<String, bool>) -> Option<bool> {
    let answers: Vec<bool> = keys(kind, origin).iter().filter_map(|k| settings.get(k).copied()).collect();
    if answers.contains(&false) {
        return Some(false);
    }
    if answers.contains(&true) {
        Some(true)
    } else {
        None
    }
}

pub fn combined_blocked(origin: &str, settings: &HashMap<String, bool>) -> bool {
    has_refusal(Kind::Camera, origin, settings) || has_refusal(Kind::Microphone, origin, settings)
}

pub fn combined_allowed(origin: &str, settings: &HashMap<String, bool>) -> bool {
    choice(Kind::Camera, origin, settings) == Choice::Allow
        && choice(Kind::Microphone, origin, settings) == Choice::Allow
}

pub fn choice(kind: Kind, origin: &str, settings: &HashMap<String, bool>) -> Choice {
    let saved: Vec<bool> = keys(kind, origin).iter().filter_map(|k| settings.get(k).copied()).collect();
    if saved.is_empty() {
        return Choice::Ask;
    }
    let distinct: std::collections::BTreeSet<bool> = saved.iter().copied().collect();
    if distinct.len() > 1 {
        return Choice::Different;
    }
    if saved[0] {
        Choice::Allow
    } else {
        Choice::Refuse
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hm(items: &[(&str, bool)]) -> HashMap<String, bool> {
        items.iter().map(|(k, v)| (k.to_string(), *v)).collect()
    }

    #[test]
    fn default_port_is_kept_in_both_spellings() {
        assert_eq!(
            keys(Kind::Camera, "https://example.com"),
            vec!["capture.https://example.com|0", "capture.https://example.com:443|0"]
        );
        assert_eq!(
            keys(Kind::Camera, "https://example.com:443"),
            vec!["capture.https://example.com|0", "capture.https://example.com:443|0"]
        );
        assert_eq!(keys(Kind::Camera, "https://example.com:8443"), vec!["capture.https://example.com:8443|0"]);
    }

    #[test]
    fn non_media_and_plain_origins_have_one_key() {
        assert_eq!(keys(Kind::Location, "https://example.com"), vec!["capture.https://example.com|location"]);
        assert_eq!(keys(Kind::Camera, "not an origin"), vec!["capture.not an origin|0"]);
    }

    #[test]
    fn a_refusal_wins_conflicts() {
        let settings = hm(&[("capture.https://example.com|0", false), ("capture.https://example.com:443|0", true)]);
        assert_eq!(media_decision(Kind::Camera, "https://example.com", &settings), Some(false));
        assert_eq!(choice(Kind::Camera, "https://example.com", &settings), Choice::Different);
    }

    #[test]
    fn no_answer_is_ask() {
        assert_eq!(choice(Kind::Camera, "https://x.y", &HashMap::new()), Choice::Ask);
        assert_eq!(media_decision(Kind::Camera, "https://x.y", &HashMap::new()), None);
    }

    #[test]
    fn combined_answers_need_both() {
        let settings = hm(&[("capture.https://x.y|0", true), ("capture.https://x.y|1", true)]);
        assert!(combined_allowed("https://x.y", &settings));
        assert!(!combined_blocked("https://x.y", &settings));
        let settings = hm(&[("capture.https://x.y|1", false)]);
        assert!(combined_blocked("https://x.y", &settings));
        assert!(!combined_allowed("https://x.y", &settings));
    }
}

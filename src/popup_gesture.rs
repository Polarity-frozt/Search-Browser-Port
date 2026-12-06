//! Port of the message reading in `PopupGesture.swift`: what a page's press
//! was, for the popup rule. The gesture bookkeeping and the relay are not
//! ported.

/// "input", or "input+cmd+shift" with the keys held.
pub fn read(body: &str) -> Option<(String, bool, bool)> {
    let parts: Vec<&str> = body.split('+').collect();
    let kind = parts.first()?;
    if !["input", "middle", "click", "menu"].contains(kind) {
        return None;
    }
    let extras = &parts[1..];
    if !extras.iter().all(|e| *e == "cmd" || *e == "shift") {
        return None;
    }
    Some((kind.to_string(), extras.contains(&"cmd"), extras.contains(&"shift")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kinds_and_modifiers() {
        assert_eq!(read("input"), Some(("input".into(), false, false)));
        assert_eq!(read("input+cmd+shift"), Some(("input".into(), true, true)));
        assert_eq!(read("click+shift"), Some(("click".into(), false, true)));
    }

    #[test]
    fn anything_else_is_none() {
        assert_eq!(read(""), None);
        assert_eq!(read("hover"), None);
        assert_eq!(read("input+alt"), None);
        assert_eq!(read("menu+cmd+cmd"), Some(("menu".into(), true, false)));
    }
}

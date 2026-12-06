//! Port of the file rules in `Screenshots.swift`: the Mac's screenshots in
//! Downloads, watched as they land. The folder watcher is macOS-only.

/// The kinds a screenshot is saved as.
pub const KINDS: &[&str] = &["png", "jpg", "jpeg", "heic", "tiff", "tif", "gif", "pdf", "bmp"];

/// How the Mac names one, in the languages it is most often set to: a
/// prefix, then a date. Only the prefixes this source spells in clear Latin
/// are kept; the others are the same rule with another word.
pub const PREFIXES: &[&str] = &[
    "Screenshot ",
    "Screen Shot ",
    "Capture d'\u{00E9}cran ",
    "Bildschirmfoto ",
    "Captura de pantalla ",
    "Schermafbeelding ",
    "Istantanea schermo ",
    "Sk\u{00E4}rmavbild ",
    "Skjermbilde ",
    "Sk\u{00E6}rmbillede ",
    "N\u{00E4}ytt\u{00F6}kuva ",
    "Zrzut ekranu ",
    "Captura de Tela ",
    "Captura de ecr\u{00E3} ",
];

/// Where screenshots go: the location the system was set to, the Desktop
/// without one, or the Desktop again if the setting names nothing there.
pub fn location(set: Option<&str>, home: &str, is_directory: impl Fn(&str) -> bool) -> String {
    let home = home.trim_end_matches('/');
    let desktop = format!("{}/Desktop", home);
    let set = match set {
        Some(text) if !text.trim().is_empty() => text.trim(),
        _ => return desktop,
    };
    let path = if let Some(rest) = set.strip_prefix("~/") {
        format!("{}/{}", home, rest)
    } else {
        set.to_string()
    };
    if is_directory(&path) {
        path
    } else {
        desktop
    }
}

/// Whether the name is one the Mac gives a screenshot: a prefix and a date.
pub fn named(name: &str) -> bool {
    let Some(prefix) = PREFIXES.iter().find(|p| name.starts_with(*p)) else { return false };
    let rest = &name[prefix.len()..];
    let digits: Vec<char> = rest.chars().take(5).collect();
    digits.len() == 5 && digits[..4].iter().all(|c| c.is_ascii_digit()) && digits[4] == '-'
}

/// Whether the file is a screenshot: of a saved kind, and either marked as one
/// by the system (`marked`, which a volume may not keep) or named as one.
pub fn is_screenshot(name: &str, marked: Option<bool>) -> bool {
    let ext = name.rsplit('.').next().unwrap_or("").to_lowercase();
    if !KINDS.contains(&ext.as_str()) {
        return false;
    }
    match marked {
        Some(marked) => marked,
        None => named(name),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_saved_kinds_only() {
        let shot = "Screenshot 2026-01-01 at 10.00.00";
        assert!(is_screenshot(&format!("{}.png", shot), None));
        assert!(is_screenshot(&format!("{}.PDF", shot), None));
        assert!(!is_screenshot("a.exe", None));
        assert!(!is_screenshot("noext", None));
        assert!(!is_screenshot("a.png", None)); // a png, but no mark and not a screenshot's name
    }

    #[test]
    fn a_mark_beats_the_name() {
        assert!(is_screenshot("shot.png", Some(true)));
        assert!(!is_screenshot("shot.png", Some(false)));
        assert!(!is_screenshot("odd.png", None));
    }

    #[test]
    fn names_need_a_prefix_and_a_date() {
        assert!(named("Screenshot 2026-11-25 at 22.33.22.png"));
        assert!(named("Bildschirmfoto 2026-11-25 um 22.33.22.png"));
        assert!(!named("Screenshot without a date.png"));
        assert!(!named("Screenshot 202-11-25.png"));
        assert!(!named("holiday.png"));
    }

    #[test]
    fn location_falls_back_to_the_desktop() {
        let exists = |path: &str| path == "C:/Pictures/Shots";
        assert_eq!(location(Some("C:/Pictures/Shots"), "C:/Users/me", exists), "C:/Pictures/Shots");
        assert_eq!(location(Some("C:/missing"), "C:/Users/me", exists), "C:/Users/me/Desktop");
        assert_eq!(location(None, "C:/Users/me", exists), "C:/Users/me/Desktop");
        assert_eq!(location(Some("~/Shots"), "C:/Users/me", |_| false), "C:/Users/me/Desktop");
    }
}

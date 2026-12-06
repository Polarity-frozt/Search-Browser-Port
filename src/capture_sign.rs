//! Port of the data logic in `CaptureSign.swift`: a tab using the camera or
//! the microphone says so, with a way to pause each.

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Capture {
    #[default]
    None,
    Active,
    Muted,
}

/// How many marks are drawn, for the room a title has left.
pub fn count(camera: Capture, microphone: Capture) -> usize {
    usize::from(camera != Capture::None) + usize::from(microphone != Capture::None)
}

/// For a tile's tooltip.
pub fn words(camera: Capture, microphone: Capture) -> Vec<String> {
    let mut said = Vec::new();
    match camera {
        Capture::Active => said.push("Using the camera".to_string()),
        Capture::Muted => said.push("Camera paused".to_string()),
        Capture::None => {}
    }
    match microphone {
        Capture::Active => said.push("Using the microphone".to_string()),
        Capture::Muted => said.push("Microphone paused".to_string()),
        Capture::None => {}
    }
    said
}

/// The button's label for a device: Pause while live, Resume while paused,
/// None when it isn't in use.
pub fn label(state: Capture, device: &str) -> Option<String> {
    match state {
        Capture::Active => Some(format!("Pause {}", device)),
        Capture::Muted => Some(format!("Resume {}", device)),
        Capture::None => None,
    }
}

/// The colour a live mark wears: macOS's own, green for the camera and
/// orange for the microphone.
pub fn tint(state: Capture, camera: bool) -> Option<&'static str> {
    match state {
        Capture::None => None,
        _ if camera => Some("green"),
        _ => Some("orange"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_only_devices_in_use() {
        assert_eq!(count(Capture::None, Capture::None), 0);
        assert_eq!(count(Capture::Active, Capture::None), 1);
        assert_eq!(count(Capture::Muted, Capture::Active), 2);
    }

    #[test]
    fn words_report_use_and_pause() {
        assert_eq!(words(Capture::Active, Capture::Muted), vec!["Using the camera", "Microphone paused"]);
        assert!(words(Capture::None, Capture::None).is_empty());
    }

    #[test]
    fn labels_toggle_between_pause_and_resume() {
        assert_eq!(label(Capture::Active, "Camera").as_deref(), Some("Pause Camera"));
        assert_eq!(label(Capture::Muted, "Camera").as_deref(), Some("Resume Camera"));
        assert_eq!(label(Capture::None, "Camera"), None);
    }

    #[test]
    fn tints_follow_the_device() {
        assert_eq!(tint(Capture::Active, true), Some("green"));
        assert_eq!(tint(Capture::Active, false), Some("orange"));
        assert_eq!(tint(Capture::None, true), None);
    }
}

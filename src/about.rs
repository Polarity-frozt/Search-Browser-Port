//! Port of the portable logic in `About.swift`: the version line and the
//! copyright. The SwiftUI window itself is a stub for now.

/// As the standard panel writes it: "Version 1.0.18 (202611221830)".
pub fn version_line(version: &str, build: &str) -> String {
    if build.is_empty() {
        format!("Version {}", version)
    } else {
        format!("Version {} ({})", version, build)
    }
}

pub const COPYRIGHT: &str = "© Office Commun · Search";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn version_line_matches_the_standard_panel() {
        assert_eq!(version_line("1.0.18", "202611221830"), "Version 1.0.18 (202611221830)");
        assert_eq!(version_line("1.0.18", ""), "Version 1.0.18");
    }
}

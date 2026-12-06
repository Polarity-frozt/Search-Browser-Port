//! Port of the settings types in `AddressLine.swift`: the always-shown
//! address bar's width and place. The view itself is a UI file.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AddressWidth {
    Small,
    Medium,
}

impl AddressWidth {
    pub const ALL: [AddressWidth; 2] = [AddressWidth::Small, AddressWidth::Medium];

    pub fn title(&self) -> &'static str {
        match self {
            AddressWidth::Small => "Small",
            AddressWidth::Medium => "Medium",
        }
    }

    pub fn width(&self) -> f64 {
        match self {
            AddressWidth::Small => 220.0,
            AddressWidth::Medium => 340.0,
        }
    }
}

/// Where the address sits with the tabs down a side.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AddressPlace {
    Side,
    Page,
}

impl AddressPlace {
    pub const ALL: [AddressPlace; 2] = [AddressPlace::Side, AddressPlace::Page];

    pub fn title(&self) -> &'static str {
        match self {
            AddressPlace::Side => "Sidebar",
            AddressPlace::Page => "Above the page",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn widths_match_the_original() {
        assert_eq!(AddressWidth::Small.width(), 220.0);
        assert_eq!(AddressWidth::Medium.width(), 340.0);
    }

    #[test]
    fn titles_are_the_settings_words() {
        assert_eq!(AddressWidth::Small.title(), "Small");
        assert_eq!(AddressPlace::Page.title(), "Above the page");
        assert_eq!(AddressPlace::Side.title(), "Sidebar");
    }
}

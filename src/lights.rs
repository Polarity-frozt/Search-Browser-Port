//! Port of the one measurable rule in `Lights.swift`: the traffic lights put
//! in place by hand, with AppKit's own spacing kept. Everything else there is
//! AppKit window surgery.

/// AppKit's spacing between the three, kept once measured: a plausible
/// measurement is trusted, anything else falls back to 20.
pub fn spacing(measured: f64) -> f64 {
    if (16.0..=32.0).contains(&measured) {
        measured
    } else {
        20.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_plausible_spacing_is_kept() {
        assert_eq!(spacing(23.0), 23.0);
        assert_eq!(spacing(16.0), 16.0);
        assert_eq!(spacing(32.0), 32.0);
    }

    #[test]
    fn an_implausible_one_falls_back() {
        assert_eq!(spacing(0.0), 20.0);
        assert_eq!(spacing(13.0), 20.0);
        assert_eq!(spacing(40.0), 20.0);
        assert_eq!(spacing(f64::NAN), 20.0);
    }
}

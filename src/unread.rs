//! Port of the logic in `UnreadBadge.swift`: what a page says is waiting,
//! read off the front of its title - "(3) WhatsApp", "(12+) •".

/// The count as the badge shows it, None for none: "3", "12+", "99+".
/// Only a count at the very front, in brackets: a number further along is
/// as likely to be a year ("Dune (2021) - IMDb").
pub fn count(title: &str) -> Option<String> {
    let title = title.trim();
    let rest = title.strip_prefix('(')?;
    let close = rest.find(')')?;
    let mut inside = rest[..close].trim();
    let more = inside.ends_with('+');
    if more {
        inside = inside[..inside.len() - 1].trim_end();
    }
    if inside.is_empty() || inside.len() > 5 || !inside.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    let n: u32 = inside.parse().ok()?;
    if n == 0 {
        return None;
    }
    if n > 99 {
        return Some("99+".into());
    }
    Some(if more { format!("{}+", n) } else { n.to_string() })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_a_leading_count() {
        assert_eq!(count("(3) WhatsApp"), Some("3".into()));
        assert_eq!(count("(12+) •"), Some("12+".into()));
        assert_eq!(count("  (7) Mail"), Some("7".into()));
    }

    #[test]
    fn caps_at_ninety_nine() {
        assert_eq!(count("(120) Chat"), Some("99+".into()));
    }

    #[test]
    fn ignores_years_and_other_positions() {
        assert_eq!(count("Dune (2021) - IMDb"), None);
        assert_eq!(count("(Hello) World"), None);
        assert_eq!(count("(0) Zero"), None);
        assert_eq!(count("no count"), None);
        assert_eq!(count("(123456) too long"), None);
    }
}

//! Port of the text logic in `TidyTitles.swift`. The language-model part is
//! a stub - there is no on-device model to ask on Windows through wry.

pub const SHORT_ENOUGH: usize = 24;
pub const LONGEST: usize = 48;
pub const MOST: usize = 400;

/// The title without its leading decorations: site names, counts, and
/// bracketed numbers that are not part of the page's name.
pub fn plain(title: &str) -> String {
    let mut rest: &str = title;
    loop {
        rest = rest.trim_start();
        let Some(first) = rest.chars().next() else { break };
        if "•·–-?*|".contains(first) {
            rest = &rest[first.len_utf8()..];
            continue;
        }
        if first == '(' || first == '[' {
            let close = if first == '(' { ')' } else { ']' };
            if let Some(end) = rest.find(close) {
                let inside = &rest[first.len_utf8()..end];
                if !inside.is_empty() && inside.chars().all(|c| c.is_ascii_digit() || ",.+".contains(c)) {
                    rest = &rest[end + close.len_utf8()..];
                    continue;
                }
            }
        }
        break;
    }
    if rest.is_empty() {
        title.to_string()
    } else {
        rest.to_string()
    }
}

/// The model's answer cleaned into a short title, or nothing when it isn't
/// meaningfully shorter than the original.
pub fn clean(answer: &str, title: &str) -> String {
    let mut text = answer.lines().next().unwrap_or("").to_string();
    if let Some(stripped) = text.strip_prefix("Short title:") {
        text = stripped.to_string();
    }
    text = text
        .trim_matches(|c: char| c.is_whitespace() || "\"'“”‘’«»‹›".contains(c))
        .to_string();
    while let Some(last) = text.chars().last() {
        if ".!?,".contains(last) {
            text.pop();
        } else {
            break;
        }
    }
    text = text.trim().to_string();
    if text.chars().count() > LONGEST {
        let cut: String = text.chars().take(LONGEST).collect();
        text = match cut.rfind(' ') {
            Some(at) => format!("{}…", &cut[..at]),
            None => format!("{}…", cut),
        };
    }
    if text.chars().count() * 4 <= title.chars().count() * 3 {
        text
    } else {
        String::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plain_drops_counts_and_site_prefixes() {
        assert_eq!(plain("(3) Inbox - Example Mail"), "Inbox - Example Mail");
        assert_eq!(plain("• GitHub"), "GitHub");
        assert_eq!(plain("(2021) Dune - IMDb"), "Dune - IMDb");
    }

    #[test]
    fn plain_keeps_what_is_not_a_number() {
        assert_eq!(plain("(Hello) World"), "(Hello) World");
        assert_eq!(plain(""), "");
    }

    #[test]
    fn clean_strips_prefix_quotes_and_endings() {
        assert_eq!(clean("Short title: \"Sourdough bread guide.\"", "How to bake sourdough bread at home: a beginner's guide | The Kitchen Blog"), "Sourdough bread guide");
    }

    #[test]
    fn clean_refuses_answers_that_are_not_shorter() {
        assert_eq!(clean("Same", "Same"), "");
        assert_eq!(clean("", "Anything at all"), "");
    }

    #[test]
    fn clean_cuts_at_a_space() {
        let long = "a".repeat(LONGEST + 10);
        let answer = format!("{} tail", long);
        let cut = clean(&answer, &"x".repeat(400));
        assert!(cut.ends_with('…'));
        assert!(cut.chars().count() <= LONGEST + 1);
    }
}

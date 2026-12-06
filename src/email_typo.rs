//! Port of `EmailTypo.swift`: "Did you mean ...?" for the email field.
//! Worked out locally; the address is never sent anywhere to be checked.

pub const PROVIDERS: &[&str] = &[
    "gmail.com", "icloud.com", "me.com", "mac.com", "outlook.com", "hotmail.com",
    "live.com", "yahoo.com", "proton.me", "protonmail.com", "pm.me", "fastmail.com",
    "hey.com", "aol.com", "gmx.com", "web.de", "qq.com", "163.com",
];

/// Real providers a letter or two away from one above: never "corrected".
pub const ALSO_REAL: &[&str] = &[
    "mail.com", "email.com", "ymail.com", "foxmail.com", "googlemail.com",
    "126.com", "msn.com", "gmx.de", "gmx.net",
];

pub const TLDS: &[&str] = &["com", "co", "net", "org", "io", "me", "app", "dev", "fr", "de", "uk"];

pub const SLIPS: &[(&str, &str)] = &[
    ("gmail.con", "gmail.com"), ("gmail.cin", "gmail.com"), ("gnail.com", "gmail.com"),
    ("gmial.com", "gmail.com"), ("gmal.com", "gmail.com"), ("gamil.com", "gmail.com"),
    ("icloud.con", "icloud.com"), ("iclod.com", "icloud.com"), ("outlok.com", "outlook.com"),
    ("hotmial.com", "hotmail.com"), ("yaho.com", "yahoo.com"),
];

pub const TLD_SLIPS: &[(&str, &str)] = &[("col", "com"), ("cmo", "com"), ("vom", "com")];

/// Damerau-Levenshtein distance (optimal string alignment).
pub fn distance(a: &str, b: &str) -> usize {
    let a: Vec<char> = a.chars().collect();
    let b: Vec<char> = b.chars().collect();
    if a.is_empty() || b.is_empty() {
        return a.len().max(b.len());
    }
    let mut d = vec![vec![0usize; b.len() + 1]; a.len() + 1];
    for (i, row) in d.iter_mut().enumerate() {
        row[0] = i;
    }
    for j in 0..=b.len() {
        d[0][j] = j;
    }
    for i in 1..=a.len() {
        for j in 1..=b.len() {
            let cost = usize::from(a[i - 1] != b[j - 1]);
            d[i][j] = (d[i - 1][j] + 1).min(d[i][j - 1] + 1).min(d[i - 1][j - 1] + cost);
            if i > 1 && j > 1 && a[i - 1] == b[j - 2] && a[i - 2] == b[j - 1] {
                d[i][j] = d[i][j].min(d[i - 2][j - 2] + 1);
            }
        }
    }
    d[a.len()][b.len()]
}

/// How far a typed domain may be from a provider.
fn reach(provider: &str) -> usize {
    let n = provider.chars().count();
    if n >= 9 { 2 } else if n >= 7 { 1 } else { 0 }
}

fn fix(domain: &str) -> Option<String> {
    if PROVIDERS.contains(&domain) || ALSO_REAL.contains(&domain) {
        return None;
    }
    if let Some((_, to)) = SLIPS.iter().find(|(from, _)| *from == domain) {
        return Some(to.to_string());
    }
    let mut best: Option<&str> = None;
    let mut best_distance = usize::MAX;
    for provider in PROVIDERS {
        let n = distance(domain, provider);
        if n > 0 && n <= reach(provider) && n < best_distance {
            best = Some(provider);
            best_distance = n;
        }
    }
    if let Some(best) = best {
        return Some(best.to_string());
    }
    let dot = domain.rfind('.')?;
    let name = &domain[..dot];
    let tld = &domain[dot + 1..];
    if name.is_empty() || TLDS.contains(&tld) {
        return None;
    }
    if let Some((_, to)) = TLD_SLIPS.iter().find(|(from, _)| *from == tld) {
        return Some(format!("{}.{}", name, to));
    }
    if tld.chars().count() < 3 {
        return None;
    }
    TLDS.iter()
        .find(|candidate| candidate.chars().count() >= 3 && distance(tld, candidate) == 1)
        .map(|near| format!("{}.{}", name, near))
}

/// The address it was likely meant to be, or None.
pub fn suggestion(email: &str) -> Option<String> {
    let email = email.trim();
    let at = email.rfind('@')?;
    if at == 0 {
        return None;
    }
    let local = &email[..at];
    let domain = email[at + 1..].to_lowercase();
    if !domain.contains('.') || domain.starts_with('.') || domain.ends_with('.') {
        return None;
    }
    let fixed = fix(&domain)?;
    if fixed == domain {
        return None;
    }
    Some(format!("{}@{}", local, fixed))
}

/// A press of Join: the line to show instead of sending, or None to send as
/// typed. Shows once for what was typed; the next press sends it.
pub fn hold(typed: &str, shown_for: Option<&str>) -> Option<String> {
    let typed = typed.trim();
    if Some(typed) == shown_for {
        return None;
    }
    suggestion(typed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn distance_is_damerau() {
        assert_eq!(distance("gmail.com", "gmail.com"), 0);
        assert_eq!(distance("gnail.com", "gmail.com"), 1);
        assert_eq!(distance("gmial.com", "gmail.com"), 1); // transposition
        assert_eq!(distance("gamil.com", "gmail.com"), 1);
    }

    #[test]
    fn known_slips_are_fixed() {
        assert_eq!(suggestion("me@gmail.con"), Some("me@gmail.com".into()));
        assert_eq!(suggestion("me@outlok.com"), Some("me@outlook.com".into()));
    }

    #[test]
    fn real_domains_are_left_alone() {
        assert_eq!(suggestion("me@mail.com"), None);
        assert_eq!(suggestion("me@gmail.com"), None);
        assert_eq!(suggestion("me@example.com"), None);
    }

    #[test]
    fn tld_slips_are_fixed() {
        assert_eq!(suggestion("me@example.cmo"), Some("me@example.com".into()));
    }

    #[test]
    fn short_tlds_are_not_guessed() {
        assert_eq!(suggestion("me@example.zz"), None);
    }

    #[test]
    fn malformed_addresses_give_nothing() {
        assert_eq!(suggestion("no-at-sign"), None);
        assert_eq!(suggestion("@gmail.con"), None);
        assert_eq!(suggestion("me@.com"), None);
    }

    #[test]
    fn hold_shows_once() {
        assert_eq!(hold(" me@gmail.con ", None), Some("me@gmail.com".into()));
        assert_eq!(hold(" me@gmail.con ", Some("me@gmail.con")), None);
    }
}

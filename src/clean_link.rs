//! Port of `CleanLink.swift`: an address without the parameters that only
//! say where a click came from. The short list is kept on purpose - a
//! parameter that might do something for the page stays, unknown ones stay.

/// Names that track and do nothing else, on any site.
pub const TRACKING: &[&str] = &[
    "fbclid", "gclid", "dclid", "gbraid", "wbraid", "msclkid", "yclid",
    "twclid", "ttclid", "mc_eid", "igshid", "igsh", "_hsenc", "_hsmi", "mkt_tok",
];

/// Names that track on some sites and may mean something on others.
pub const TRACKING_ON: &[(&str, &[&str])] = &[("si", &["youtube.com", "youtu.be", "spotify.com"])];

/// A signed address: S3, Google Cloud, CloudFront and the like.
pub const SIGNATURES: &[&str] = &["x-amz-signature", "x-goog-signature", "signature", "sig"];

pub fn tracks(name: &str, host: &str) -> bool {
    if name.starts_with("utm_") || TRACKING.contains(&name) {
        return true;
    }
    match TRACKING_ON.iter().find(|(n, _)| *n == name) {
        Some((_, sites)) => sites.iter().any(|s| host == *s || host.ends_with(&format!(".{}", s))),
        None => false,
    }
}

/// The address without its tracking parameters, or the same address when
/// there is nothing to take out or it can't be touched safely.
pub fn clean(url: &str) -> String {
    let (before_fragment, fragment) = match url.split_once('#') {
        Some((b, f)) => (b, Some(f)),
        None => (url, None),
    };
    let (base, query) = match before_fragment.split_once('?') {
        Some((b, q)) => (b, q),
        None => return url.to_string(),
    };
    if query.is_empty() {
        return url.to_string();
    }
    let scheme_ok = base.get(..7).map(|s| s.eq_ignore_ascii_case("http://")).unwrap_or(false)
        || base.get(..8).map(|s| s.eq_ignore_ascii_case("https://")).unwrap_or(false);
    if !scheme_ok {
        return url.to_string();
    }
    let after_scheme = &base[base.find("://").map(|i| i + 3).unwrap_or(0)..];
    let host = after_scheme
        .split(|c| c == '/' || c == ':' || c == '?')
        .next()
        .unwrap_or("")
        .to_lowercase();

    let pieces: Vec<&str> = query.split('&').collect();
    let names: Vec<String> = pieces
        .iter()
        .map(|piece| {
            let raw = piece.split('=').next().unwrap_or("");
            percent_decode(&raw.replace('+', " ")).to_lowercase()
        })
        .collect();
    if names.iter().any(|n| SIGNATURES.contains(&n.as_str())) {
        return url.to_string();
    }
    let kept: Vec<&str> = pieces
        .iter()
        .zip(names.iter())
        .filter(|(_, name)| !tracks(name, &host))
        .map(|(piece, _)| *piece)
        .collect();
    if kept.len() == pieces.len() {
        return url.to_string();
    }
    let mut out = String::from(base);
    if !kept.is_empty() {
        out.push('?');
        out.push_str(&kept.join("&"));
    }
    if let Some(fragment) = fragment {
        out.push('#');
        out.push_str(fragment);
    }
    out
}

fn percent_decode(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out: Vec<u8> = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let (Some(hi), Some(lo)) = (hex_val(bytes[i + 1]), hex_val(bytes[i + 2])) {
                out.push(hi * 16 + lo);
                i += 3;
                continue;
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn hex_val(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn removes_utm_and_click_ids() {
        assert_eq!(
            clean("https://example.com/page?utm_source=x&utm_medium=y&id=3"),
            "https://example.com/page?id=3"
        );
        assert_eq!(clean("https://example.com/?fbclid=abc"), "https://example.com/");
    }

    #[test]
    fn keeps_unknown_parameters_and_order() {
        assert_eq!(clean("https://example.com/?a=1&b=2"), "https://example.com/?a=1&b=2");
        assert_eq!(
            clean("https://example.com/?z=1&utm_x=2&a=3"),
            "https://example.com/?z=1&a=3"
        );
    }

    #[test]
    fn si_only_tracks_on_listed_sites() {
        assert_eq!(clean("https://youtube.com/watch?si=abc&v=1"), "https://youtube.com/watch?v=1");
        assert_eq!(clean("https://example.com/?si=abc"), "https://example.com/?si=abc");
    }

    #[test]
    fn signed_addresses_are_untouched() {
        let signed = "https://bucket.s3.amazonaws.com/f?X-Amz-Signature=deadbeef&utm_source=x";
        assert_eq!(clean(signed), signed);
    }

    #[test]
    fn fragment_survives() {
        assert_eq!(
            clean("https://example.com/?utm_a=1&k=2#sec"),
            "https://example.com/?k=2#sec"
        );
    }

    #[test]
    fn percent_encoded_names_are_decoded() {
        assert_eq!(
            clean("https://example.com/?utm%5Fsource=x&keep=1"),
            "https://example.com/?keep=1"
        );
    }
}

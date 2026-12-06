//! Port of `ExtensionRedirectPolicy.swift`: a website may return only to an
//! extension page its manifest exposes. Unsupported declarations are
//! refused, never made more permissive.

/// A target page, as the policy reads it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Target {
    pub scheme: String,
    pub host: Option<String>,
    pub has_user: bool,
    pub has_password: bool,
    pub has_port: bool,
    /// Percent-encoded path.
    pub encoded_path: String,
}

impl Target {
    pub fn new(scheme: &str, host: &str) -> Self {
        Target {
            scheme: scheme.to_string(),
            host: Some(host.to_string()),
            has_user: false,
            has_password: false,
            has_port: false,
            encoded_path: "/".into(),
        }
    }
}

/// Where the page was.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Origin {
    pub scheme: String,
    pub host: Option<String>,
    pub has_user: bool,
    pub has_password: bool,
}

impl Origin {
    pub fn new(scheme: &str, host: &str) -> Self {
        Origin { scheme: scheme.to_string(), host: Some(host.to_string()), has_user: false, has_password: false }
    }
}

/// The manifest's accessible-resources declaration.
#[derive(Debug, Clone, PartialEq)]
pub enum Manifest {
    V2 { resources: Vec<String> },
    V3 { rules: Vec<War> },
    Other,
}

#[derive(Debug, Clone, PartialEq)]
pub struct War {
    pub resources: Vec<String>,
    pub matches: Vec<String>,
    pub use_dynamic_url: Option<bool>,
}

/// A redirect to an extension's own file arrives with `?` and `#` escaped into
/// the path: the first escaped one is put back as Chrome reads it.
pub fn rule_target(target: &str) -> String {
    if target.contains('?') || target.contains('#') {
        return target.to_string();
    }
    let Some(scheme_end) = target.find("://") else {
        return target.to_string();
    };
    let after = scheme_end + 3;
    let path_start = target[after..].find('/').map(|i| after + i).unwrap_or(target.len());
    let path = &target[path_start..];
    let lower = path.to_lowercase();
    let query = lower.find("%3f");
    let fragment = lower.find("%23");
    let (at, is_query) = match (query, fragment) {
        (Some(a), Some(b)) => if a < b { (a, true) } else { (b, false) },
        (Some(a), None) => (a, true),
        (None, Some(b)) => (b, false),
        (None, None) => return target.to_string(),
    };
    let rest = &path[at + 3..];
    let mut out = format!("{}{}", &target[..path_start], &path[..at]);
    if is_query {
        let lower_rest = rest.to_lowercase();
        if let Some(h) = lower_rest.find("%23") {
            out.push('?');
            out.push_str(&rest[..h]);
            out.push('#');
            out.push_str(&rest[h + 3..]);
        } else {
            out.push('?');
            out.push_str(rest);
        }
    } else {
        out.push('#');
        out.push_str(rest);
    }
    out
}

/// `from_rule`: an extension's own rule sent the tab there, and Chrome's rule
/// then applies to plain http sites too: the file has to be exposed by scheme.
pub fn allows(target: &Target, source: &Origin, manifest: &Manifest, from_rule: bool) -> bool {
    let source_scheme = source.scheme.to_lowercase();
    if target.scheme.to_lowercase() != "chrome-extension"
        || target.host.is_none()
        || target.has_user
        || target.has_password
        || target.has_port
    {
        return false;
    }
    if !(source_scheme == "https" || (from_rule && source_scheme == "http")) {
        return false;
    }
    if source.host.is_none() || source.has_user || source.has_password {
        return false;
    }

    // Fail closed on encodings with inconsistent path interpretations.
    let encoded = &target.encoded_path;
    let lower = encoded.to_lowercase();
    if !encoded.starts_with('/') || lower.contains("%2f") || lower.contains("%5c") {
        return false;
    }
    let Some(decoded) = percent_decode(encoded) else { return false };
    if decoded.contains('\\') || decoded.contains('%') || decoded.chars().any(|c| c.is_control()) {
        return false;
    }
    let path = &decoded[1..];
    if path.is_empty()
        || path.split('/').any(|segment| segment.is_empty() || segment == "." || segment == "..")
    {
        return false;
    }

    match manifest {
        // MV2 lists resources, without MV3's per-origin declarations.
        Manifest::V2 { resources } => resources.iter().any(|r| resource(path, r)),
        Manifest::V3 { rules } => rules.iter().any(|rule| {
            if let Some(dynamic) = rule.use_dynamic_url {
                if !(!dynamic || from_rule) {
                    return false;
                }
            }
            rule.resources.iter().any(|r| resource(path, r))
                && rule.matches.iter().any(|m| origin(source, m))
        }),
        Manifest::Other => false,
    }
}

/// Only the '*' wildcard. Other regex metacharacters stay literal.
fn resource(path: &str, pattern: &str) -> bool {
    if pattern.is_empty() || pattern.contains('\\') || pattern.contains('%') || pattern.chars().any(|c| c.is_control()) {
        return false;
    }
    let clean = pattern.strip_prefix('/').unwrap_or(pattern);
    if clean.split('/').any(|segment| segment.is_empty() || segment == "." || segment == "..") {
        return false;
    }
    glob(clean, path)
}

/// The pattern's '*' matches any run, anchored at both ends.
fn glob(pattern: &str, text: &str) -> bool {
    let parts: Vec<&str> = pattern.split('*').collect();
    let mut rest = text;
    for (index, part) in parts.iter().enumerate() {
        if index == 0 {
            match rest.strip_prefix(part) {
                Some(tail) => rest = tail,
                None => return false,
            }
        } else if index == parts.len() - 1 {
            return rest.ends_with(part);
        } else {
            match rest.find(part) {
                Some(at) => rest = &rest[at + part.len()..],
                None => return false,
            }
        }
    }
    parts.len() == 1 && rest.is_empty()
}

/// HTTPS callers, and http ones only for a rule's redirect. Unsupported
/// syntax is deliberately rejected.
fn origin(source: &Origin, pattern: &str) -> bool {
    if pattern == "<all_urls>" {
        return true;
    }
    let Some(separator) = pattern.find("://") else { return false };
    let Some(host) = source.host.as_deref().map(str::to_lowercase) else { return false };
    let scheme = pattern[..separator].to_lowercase();
    if !(scheme == source.scheme.to_lowercase() || scheme == "*") {
        return false;
    }
    let remainder = &pattern[separator + 3..];
    let Some(slash) = remainder.find('/') else { return false };
    if &remainder[slash..] != "/*" {
        return false;
    }
    let allowed = remainder[..slash].to_lowercase();
    if allowed.is_empty()
        || allowed.contains(':')
        || allowed.contains('@')
        || allowed.contains('%')
        || allowed.contains('\\')
    {
        return false;
    }
    if allowed == "*" {
        return true;
    }
    if let Some(suffix) = allowed.strip_prefix("*.") {
        if suffix.is_empty() || suffix.contains('*') {
            return false;
        }
        return host == suffix || host.ends_with(&format!(".{}", suffix));
    }
    !allowed.contains('*') && host == allowed
}

fn percent_decode(text: &str) -> Option<String> {
    let bytes = text.as_bytes();
    let mut out: Vec<u8> = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' {
            if i + 2 >= bytes.len() {
                return None;
            }
            let hi = (bytes[i + 1] as char).to_digit(16)?;
            let lo = (bytes[i + 2] as char).to_digit(16)?;
            out.push((hi * 16 + lo) as u8);
            i += 3;
        } else {
            out.push(bytes[i]);
            i += 1;
        }
    }
    String::from_utf8(out).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escaped_query_and_fragment_are_put_back() {
        assert_eq!(
            rule_target("chrome-extension://abc/blocked.html%3fsite%3dx%23part"),
            "chrome-extension://abc/blocked.html?site%3dx#part"
        );
        assert_eq!(rule_target("chrome-extension://abc/a%23b%3fc"), "chrome-extension://abc/a#b%3fc");
        assert_eq!(rule_target("chrome-extension://abc/plain.html"), "chrome-extension://abc/plain.html");
        assert_eq!(rule_target("chrome-extension://abc/a?b"), "chrome-extension://abc/a?b");
    }

    fn target(path: &str) -> Target {
        Target { encoded_path: path.into(), ..Target::new("chrome-extension", "abc") }
    }

    fn page_origin() -> Origin {
        Origin::new("https", "example.com")
    }

    #[test]
    fn a_v2_resource_must_be_listed() {
        let manifest = Manifest::V2 { resources: vec!["img/*.png".into()] };
        assert!(allows(&target("/img/a.png"), &page_origin(), &manifest, false));
        assert!(!allows(&target("/img/a.gif"), &page_origin(), &manifest, false));
        assert!(!allows(&target("/other/a.png"), &page_origin(), &manifest, false));
    }

    #[test]
    fn a_v3_origin_must_match_too() {
        let rule = War {
            resources: vec!["blocked.html".into()],
            matches: vec!["https://example.com/*".into()],
            use_dynamic_url: None,
        };
        let manifest = Manifest::V3 { rules: vec![rule] };
        assert!(allows(&target("/blocked.html"), &page_origin(), &manifest, false));
        assert!(!allows(&target("/blocked.html"), &Origin::new("https", "other.com"), &manifest, false));
    }

    #[test]
    fn dynamic_origins_are_refused_except_for_a_rule() {
        let rule = War {
            resources: vec!["blocked.html".into()],
            matches: vec!["https://example.com/*".into()],
            use_dynamic_url: Some(true),
        };
        let manifest = Manifest::V3 { rules: vec![rule] };
        assert!(!allows(&target("/blocked.html"), &page_origin(), &manifest, false));
        assert!(allows(&target("/blocked.html"), &page_origin(), &manifest, true));
    }

    #[test]
    fn plain_http_sources_only_from_a_rule() {
        let manifest = Manifest::V2 { resources: vec!["a.html".into()] };
        let http = Origin::new("http", "example.com");
        assert!(!allows(&target("/a.html"), &http, &manifest, false));
        assert!(allows(&target("/a.html"), &http, &manifest, true));
    }

    #[test]
    fn traversal_and_ambiguous_encodings_are_refused() {
        let manifest = Manifest::V2 { resources: vec!["*".into()] };
        assert!(!allows(&target("/a/../b"), &page_origin(), &manifest, false));
        assert!(!allows(&target("/a%2fb"), &page_origin(), &manifest, false));
        assert!(!allows(&target("/a%5cb"), &page_origin(), &manifest, false));
        assert!(!allows(&target("/a//b"), &page_origin(), &manifest, false));
    }

    #[test]
    fn a_non_extension_target_is_refused() {
        let manifest = Manifest::V2 { resources: vec!["*".into()] };
        assert!(!allows(&Target::new("https", "abc"), &page_origin(), &manifest, false));
        assert!(!allows(&Target { has_user: true, ..target("/x") }, &page_origin(), &manifest, false));
    }

    #[test]
    fn wildcard_origins() {
        let source = Origin::new("https", "sub.example.com");
        let exact = Origin::new("https", "example.com");
        assert!(origin(&source, "<all_urls>"));
        assert!(origin(&source, "https://*.example.com/*"));
        assert!(origin(&exact, "https://example.com/*"));
        assert!(origin(&source, "*://sub.example.com/*"));
        assert!(!origin(&source, "http://sub.example.com/*"));
        assert!(!origin(&source, "https://other.com/*"));
        assert!(!origin(&source, "https://sub.example.com"));
    }
}

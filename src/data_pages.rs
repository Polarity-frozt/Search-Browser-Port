//! Port of the file-type rules in `DataPages.swift`: XML shows as its tree,
//! JSON gets a pretty-print box. The script itself stays page-side.

/// The type is XML as the original reads it: ends with "xml", at the start
/// or after "/" or "+".
pub fn xml_like(content_type: &str) -> bool {
    let t = content_type.to_lowercase();
    match t.strip_suffix("xml") {
        Some(before) => before.is_empty() || before.ends_with('/') || before.ends_with('+'),
        None => false,
    }
}

/// Only a document that is XML and nothing else is drawn as a tree:
/// XHTML, SVG and MathML are pages and pictures, and a file that names a
/// stylesheet for itself is drawn the way it asked.
pub fn is_xml_tree(content_type: &str, root_namespace: &str, has_xml_stylesheet: bool) -> bool {
    if has_xml_stylesheet {
        return false;
    }
    if ["http://www.w3.org/1999/xhtml", "http://www.w3.org/2000/svg", "http://www.w3.org/1998/Math/MathML"]
        .contains(&root_namespace)
    {
        return false;
    }
    xml_like(content_type)
}

/// The JSON types the pretty-print box is for.
pub fn is_json(content_type: &str) -> bool {
    let t = content_type.to_lowercase();
    let main = t.split(';').next().unwrap_or("").trim();
    if main == "text/json" {
        return true;
    }
    let Some(rest) = main.strip_prefix("application/") else { return false };
    let rest = rest.strip_suffix("json").unwrap_or("");
    if rest.is_empty() {
        return main == "application/json";
    }
    // application/<something>+json, where <something> is word chars, . or -
    rest.ends_with('+')
        && rest[..rest.len() - 1]
            .chars()
            .all(|c| c.is_alphanumeric() || c == '.' || c == '-' || c == '_')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn xml_types() {
        assert!(xml_like("application/xml"));
        assert!(xml_like("text/xml"));
        assert!(xml_like("application/rss+xml"));
        assert!(!xml_like("application/xhtml+xml.js"));
        assert!(!xml_like("text/html"));
    }

    #[test]
    fn only_plain_xml_is_a_tree() {
        assert!(is_xml_tree("application/xml", "urn:x", false));
        assert!(!is_xml_tree("application/xml", "urn:x", true));
        assert!(!is_xml_tree("application/xml", "http://www.w3.org/1999/xhtml", false));
        assert!(!is_xml_tree("application/xml", "http://www.w3.org/2000/svg", false));
        assert!(!is_xml_tree("text/html", "urn:x", false));
    }

    #[test]
    fn json_types() {
        assert!(is_json("application/json"));
        assert!(is_json("text/json"));
        assert!(is_json("application/ld+json"));
        assert!(is_json("application/vnd.api+json"));
        assert!(!is_json("text/html"));
        assert!(!is_json("application/jsonx"));
    }
}

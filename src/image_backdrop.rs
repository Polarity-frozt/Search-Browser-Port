//! Port of `ImageBackdrop.swift`: a picture opened in a tab of its own sits
//! on a neutral dark grey instead of the page's white.

/// The grey behind the picture.
pub const COLOUR: &str = "#1c1c1e";

/// The script injected before the document has a body, so the white is
/// never drawn first. Only a document that is itself an image.
pub fn script() -> String {
    format!(
        r#"
    (() => {{
      try {{
        if (!/^image\//i.test(document.contentType || "")) return;
        const sheet = new CSSStyleSheet();
        sheet.replaceSync("html, body {{ background: {colour} !important; }}");
        document.adoptedStyleSheets = [...document.adoptedStyleSheets, sheet];
      }} catch (_) {{}}
    }})();
    "#,
        colour = COLOUR
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn script_only_touches_image_documents() {
        let js = script();
        assert!(js.contains("^image\\/"));
        assert!(js.contains(COLOUR));
        assert!(js.contains("adoptedStyleSheets"));
    }
}

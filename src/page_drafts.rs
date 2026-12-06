//! Port of the field rule in `PageDrafts.swift`: only a frame with a
//! hand-edited field registers. The WebKit message plumbing is not ported.

/// Whether an element that got input is one whose draft is worth asking
/// about: a textarea, something content-editable, or a text-like input.
pub fn eligible(tag: &str, input_type: &str, is_content_editable: bool) -> bool {
    is_content_editable
        || tag == "textarea"
        || (tag == "input" && ["text", "email", "url", "tel", "number"].contains(&input_type))
}

/// Whether a field still holds a draft: what `__officeDrafts` answers with,
/// field by field.
pub fn holds_draft(is_content_editable: bool, text_content: &str, value: &str, default_value: &str) -> bool {
    if is_content_editable {
        !text_content.trim().is_empty()
    } else {
        !value.trim().is_empty() && value != default_value
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_text_like_fields_count() {
        assert!(eligible("textarea", "", false));
        assert!(eligible("div", "", true));
        assert!(eligible("input", "email", false));
        assert!(eligible("input", "number", false));
        assert!(!eligible("input", "password", false));
        assert!(!eligible("input", "checkbox", false));
        assert!(!eligible("select", "", false));
    }

    #[test]
    fn a_draft_is_unsent_text() {
        assert!(holds_draft(false, "", "hello", ""));
        assert!(!holds_draft(false, "", "", ""));
        assert!(!holds_draft(false, "", "same", "same"));
        assert!(!holds_draft(false, "", "   ", ""));
        assert!(holds_draft(true, "typed", "", ""));
        assert!(!holds_draft(true, "   ", "", ""));
    }
}

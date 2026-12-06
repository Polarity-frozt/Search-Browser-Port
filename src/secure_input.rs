//! Port of the logic in `SecureInput.swift`: keep Secure Event Input from
//! staying stuck on the process after a password field loses focus.
//!
//! The AppKit view walking is not ported; the responder rules and the drain
//! loop are.

/// What holds first responder in the key window.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Responder {
    /// A web view (or a descendant of one), and whether it is in the key
    /// window.
    Web { in_key_window: bool },
    SecureField,
    /// A field editor of a secure field.
    SecureEditor,
    Other,
}

/// Whether the process can legitimately hold Secure Event Input: any focused
/// web view in the key window (active app or not), or, while the app is
/// active, a secure text field (or its field editor).
pub fn may_need(app_active: bool, window_visible: bool, window_miniaturized: bool, responder: Responder) -> bool {
    if !window_visible || window_miniaturized {
        return false;
    }
    match responder {
        Responder::Web { in_key_window } => in_key_window,
        Responder::SecureField | Responder::SecureEditor => app_active,
        Responder::Other => false,
    }
}

/// Drains the process's own Secure Event Input count while no visible
/// responder needs it. Only this process's count is touched.
pub fn drain(is_enabled: impl Fn() -> bool, disable: impl Fn() -> bool, limit: usize) -> usize {
    let mut released = 0;
    while released < limit && is_enabled() && disable() {
        released += 1;
    }
    released
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn web_responder_needs_it_regardless_of_app_activity() {
        assert!(may_need(false, true, false, Responder::Web { in_key_window: true }));
        assert!(!may_need(true, true, false, Responder::Web { in_key_window: false }));
    }

    #[test]
    fn native_secure_fields_only_while_active() {
        assert!(may_need(true, true, false, Responder::SecureField));
        assert!(may_need(true, true, false, Responder::SecureEditor));
        assert!(!may_need(false, true, false, Responder::SecureField));
        assert!(!may_need(true, true, false, Responder::Other));
    }

    #[test]
    fn hidden_or_miniaturized_windows_need_nothing() {
        assert!(!may_need(true, false, false, Responder::Web { in_key_window: true }));
        assert!(!may_need(true, true, true, Responder::Web { in_key_window: true }));
    }

    #[test]
    fn drain_stops_at_zero_limit_or_disabled() {
        assert_eq!(drain(|| true, || true, 3), 3);
        assert_eq!(drain(|| false, || true, 32), 0);
        let count = std::cell::Cell::new(2);
        let released = drain(|| true, || {
            if count.get() > 0 {
                count.set(count.get() - 1);
                true
            } else {
                false
            }
        }, 32);
        assert_eq!(released, 2);
    }
}

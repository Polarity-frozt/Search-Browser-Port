//! Port of the decision flow in `SiteLocation.swift`: where you are, for a
//! page you let ask. The CoreLocation provider and WebKit's C provider are
//! macOS-only; the states they feed are ported.

/// The location authorization, as CoreLocation reports it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    NotDetermined,
    Denied,
    Restricted,
    Authorized,
}

/// What to do when a page you allowed starts updating.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Start {
    Ask,
    Refuse,
    Begin,
    Fail,
}

pub fn start(status: Status, has_locator: bool) -> Start {
    if !has_locator {
        return Start::Fail;
    }
    match status {
        Status::NotDetermined => Start::Ask,
        Status::Denied | Status::Restricted => Start::Refuse,
        Status::Authorized => Start::Begin,
    }
}

/// What a change of authorization does, while something waits for a position.
pub fn status_changed(status: Status, waiting: bool) -> Option<Start> {
    if !waiting {
        return None;
    }
    match status {
        Status::NotDetermined => None,
        Status::Denied | Status::Restricted => Some(Start::Refuse),
        Status::Authorized => Some(Start::Begin),
    }
}

/// What a location error means.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Failure {
    /// Not known yet: CoreLocation is still looking.
    KeepTrying,
    Refuse,
    Fail,
}

/// CLError codes: locationUnknown, denied.
pub const LOCATION_UNKNOWN: i32 = 0;
pub const DENIED: i32 = 1;

pub fn failed(error_code: i32) -> Failure {
    match error_code {
        LOCATION_UNKNOWN => Failure::KeepTrying,
        DENIED => Failure::Refuse,
        _ => Failure::Fail,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn start_follows_the_authorization() {
        assert_eq!(start(Status::NotDetermined, true), Start::Ask);
        assert_eq!(start(Status::Denied, true), Start::Refuse);
        assert_eq!(start(Status::Restricted, true), Start::Refuse);
        assert_eq!(start(Status::Authorized, true), Start::Begin);
        assert_eq!(start(Status::Authorized, false), Start::Fail);
    }

    #[test]
    fn a_change_only_matters_while_waiting() {
        assert_eq!(status_changed(Status::Authorized, false), None);
        assert_eq!(status_changed(Status::NotDetermined, true), None);
        assert_eq!(status_changed(Status::Authorized, true), Some(Start::Begin));
        assert_eq!(status_changed(Status::Denied, true), Some(Start::Refuse));
    }

    #[test]
    fn errors_are_told_apart() {
        assert_eq!(failed(LOCATION_UNKNOWN), Failure::KeepTrying);
        assert_eq!(failed(DENIED), Failure::Refuse);
        assert_eq!(failed(999), Failure::Fail);
    }
}

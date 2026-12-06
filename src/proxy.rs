//! Port of the validation in `Proxy.swift`: an HTTP CONNECT or SOCKS5 proxy
//! that everything Search fetches goes through. The network plumbing is
//! macOS/WinRT-bound and not ported.

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Mode {
    #[default]
    System,
    Http,
    Socks5,
}

impl Mode {
    pub const ALL: [Mode; 3] = [Mode::System, Mode::Http, Mode::Socks5];

    pub fn title(&self) -> &'static str {
        match self {
            Mode::System => "Off, or the PC's own",
            Mode::Http => "HTTP",
            Mode::Socks5 => "SOCKS5",
        }
    }
}

/// Kept direct whatever the proxy says: this PC and .local names.
pub const DIRECT: &[&str] = &["localhost", "127.0.0.1", "::1", "local"];

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ProxySettingsValue {
    pub mode: Mode,
    pub host: String,
    pub port: String,
    pub username: String,
}

impl ProxySettingsValue {
    /// The host as typed, in the form the endpoint wants: brackets off an
    /// IPv6 address, and a colon refused unless what it is part of really
    /// is one.
    pub fn bare(&self) -> Option<String> {
        let mut text = self.host.trim().to_string();
        if text.starts_with('[') && text.ends_with(']') {
            text = text[1..text.len() - 1].to_string();
        }
        if text.is_empty()
            || text.chars().any(char::is_whitespace)
            || text.contains("://")
            || text.contains('/')
            || text.contains('@')
        {
            return None;
        }
        if text.contains(':') && !is_ipv6(&text) {
            return None;
        }
        Some(text)
    }

    /// What Settings says under the fields, or None when it is ready.
    pub fn validation(&self) -> Option<String> {
        if self.mode == Mode::System {
            return None;
        }
        if self.bare().is_none() {
            return Some("Enter a host name or IP address on its own, without a scheme, a port or a path.".into());
        }
        match self.port.parse::<u16>() {
            Ok(number) if number > 0 => None,
            _ => Some("Enter a port from 1 to 65535.".into()),
        }
    }

    /// What to proxy, or None when nothing should be: a proxy is either
    /// whole and used, or absent.
    pub fn configuration(&self) -> Option<(Mode, String, u16, String)> {
        if self.mode == Mode::System || self.validation().is_some() {
            return None;
        }
        let host = self.bare()?;
        let port: u16 = self.port.parse().ok()?;
        Some((self.mode, host, port, self.username.clone()))
    }
}

/// A rough IPv6 check: hex groups and at most one empty one, with an
/// optional trailing IPv4 part.
fn is_ipv6(text: &str) -> bool {
    let (head, tail) = match text.rsplit_once(':') {
        Some((head, tail)) if tail.contains('.') => (head, Some(tail)),
        _ => (text, None),
    };
    if let Some(v4) = tail {
        let parts: Vec<&str> = v4.split('.').collect();
        if parts.len() != 4 || !parts.iter().all(|p| p.parse::<u8>().is_ok()) {
            return false;
        }
    }
    let groups: Vec<&str> = head.split(':').collect();
    let empties = groups.iter().filter(|g| g.is_empty()).count();
    let ok_len = if empties == 0 { groups.len() <= 8 } else { empties <= 2 && groups.len() - empties <= 7 };
    ok_len
        && groups
            .iter()
            .all(|g| g.is_empty() || (g.len() <= 4 && g.chars().all(|c| c.is_ascii_hexdigit())))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn value(host: &str, port: &str) -> ProxySettingsValue {
        ProxySettingsValue { mode: Mode::Http, host: host.into(), port: port.into(), username: String::new() }
    }

    #[test]
    fn a_plain_host_is_taken_bare() {
        assert_eq!(value(" 127.0.0.1 ", "7890").bare(), Some("127.0.0.1".into()));
        assert_eq!(value("[::1]", "7890").bare(), Some("::1".into()));
        assert_eq!(value("proxy.example", "7890").bare(), Some("proxy.example".into()));
    }

    #[test]
    fn smuggled_ports_and_schemes_are_refused() {
        assert_eq!(value("localhost:8080", "7890").bare(), None);
        assert_eq!(value("http://proxy", "7890").bare(), None);
        assert_eq!(value("proxy/path", "7890").bare(), None);
        assert_eq!(value("user@proxy", "7890").bare(), None);
        assert_eq!(value("two words", "7890").bare(), None);
        assert_eq!(value("", "7890").bare(), None);
    }

    #[test]
    fn a_port_is_a_number_in_range() {
        assert_eq!(value("p", "0").validation().as_deref(), Some("Enter a port from 1 to 65535."));
        assert_eq!(value("p", "nope").validation().as_deref(), Some("Enter a port from 1 to 65535."));
        assert_eq!(value("p", "65536").validation().as_deref(), Some("Enter a port from 1 to 65535."));
        assert_eq!(value("p", "7890").validation(), None);
    }

    #[test]
    fn system_mode_has_nothing_to_say() {
        let mut v = value("bad host", "x");
        v.mode = Mode::System;
        assert_eq!(v.validation(), None);
        assert_eq!(v.configuration(), None);
    }

    #[test]
    fn a_whole_setting_configures() {
        let v = value("127.0.0.1", "7890");
        assert_eq!(v.configuration(), Some((Mode::Http, "127.0.0.1".into(), 7890, String::new())));
        assert_eq!(value("p", "").configuration(), None);
    }

    #[test]
    fn ipv6_shapes() {
        assert!(is_ipv6("::1"));
        assert!(is_ipv6("2001:db8::1"));
        assert!(is_ipv6("::ffff:192.168.1.1"));
        assert!(!is_ipv6("example.com"));
        assert!(!is_ipv6("1:2:3:4:5:6:7:8:9"));
    }
}

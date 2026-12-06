//! Port of `HTTPAuthentication.swift`: the space a sign-in is for, and the
//! rules about filling and remembering it. The NSAlert prompt is not ported.

/// One protection space, as the server names it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HTTPAuthSpace {
    pub scheme: String,
    pub host: String,
    pub port: i32,
    pub realm: Option<String>,
    pub method: String,
}

pub const METHOD_BASIC: &str = "NSURLAuthenticationMethodHTTPBasic";
pub const METHOD_DIGEST: &str = "NSURLAuthenticationMethodHTTPDigest";
pub const METHOD_NTLM: &str = "NSURLAuthenticationMethodNTLM";

impl HTTPAuthSpace {
    /// None for a proxy, another scheme, an empty host or another method.
    pub fn new(
        scheme: &str,
        host: &str,
        port: i32,
        realm: Option<&str>,
        method: &str,
        is_proxy: bool,
    ) -> Option<Self> {
        let scheme = scheme.to_lowercase();
        if is_proxy
            || !(scheme == "http" || scheme == "https")
            || host.is_empty()
            || ![METHOD_BASIC, METHOD_DIGEST, METHOD_NTLM].contains(&method)
        {
            return None;
        }
        let port = if port == 0 {
            if scheme == "https" { 443 } else { 80 }
        } else {
            port
        };
        Some(HTTPAuthSpace {
            scheme,
            host: host.to_lowercase(),
            port,
            realm: realm.filter(|r| !r.is_empty()).map(str::to_string),
            method: method.to_string(),
        })
    }

    pub fn origin(&self) -> String {
        let standard = (self.scheme == "https" && self.port == 443)
            || (self.scheme == "http" && self.port == 80);
        let authority = if self.host.contains(':') && !self.host.starts_with('[') {
            format!("[{}]", self.host)
        } else {
            self.host.clone()
        };
        if standard {
            format!("{}://{}", self.scheme, authority)
        } else {
            format!("{}://{}:{}", self.scheme, authority, self.port)
        }
    }
}

/// Whether a sign-in may be filled and remembered: only when the server
/// asking is the page the tab is on.
pub fn for_page(page_host: Option<&str>, asking: &str) -> bool {
    match page_host {
        Some(host) if !host.is_empty() => host.to_lowercase() == asking.to_lowercase(),
        _ => false,
    }
}

/// Unchecking Remember forgets the sign-in the prompt was filled with, even
/// when another name was typed over it. The save/forget callbacks stand in
/// for the keychain.
pub fn submit(
    user: &str,
    password: &str,
    space: &HTTPAuthSpace,
    remember: bool,
    remembered: Option<&str>,
    save: impl Fn(&str, &str, &str) -> bool,
    forget: impl Fn(&str) -> bool,
) -> bool {
    if remember {
        if password.is_empty() {
            return true;
        }
        return save(&space.host, user, password);
    }
    let mut names: Vec<&str> = vec![user];
    if let Some(remembered) = remembered {
        if remembered != user {
            names.push(remembered);
        }
    }
    names.into_iter().map(forget).all(|ok| ok)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn space() -> HTTPAuthSpace {
        HTTPAuthSpace::new("HTTPS", "Example.com", 0, Some("R"), METHOD_BASIC, false).unwrap()
    }

    #[test]
    fn spaces_take_only_real_web_auth() {
        assert!(HTTPAuthSpace::new("http", "h", 8080, None, METHOD_NTLM, false).is_some());
        assert!(HTTPAuthSpace::new("http", "h", 0, None, METHOD_BASIC, true).is_none());
        assert!(HTTPAuthSpace::new("ftp", "h", 0, None, METHOD_BASIC, false).is_none());
        assert!(HTTPAuthSpace::new("http", "", 0, None, METHOD_BASIC, false).is_none());
        assert!(HTTPAuthSpace::new("http", "h", 0, None, "other", false).is_none());
    }

    #[test]
    fn defaults_and_normalisation() {
        let s = space();
        assert_eq!(s.host, "example.com");
        assert_eq!(s.port, 443);
        assert_eq!(s.origin(), "https://example.com");
        let http = HTTPAuthSpace::new("http", "h", 8080, None, METHOD_BASIC, false).unwrap();
        assert_eq!(http.origin(), "http://h:8080");
        let v6 = HTTPAuthSpace::new("https", "::1", 0, None, METHOD_BASIC, false).unwrap();
        assert_eq!(v6.origin(), "https://[::1]");
    }

    #[test]
    fn empty_realm_is_none() {
        let s = HTTPAuthSpace::new("http", "h", 0, Some(""), METHOD_BASIC, false).unwrap();
        assert_eq!(s.realm, None);
    }

    #[test]
    fn remembering_only_for_the_page_asking() {
        assert!(for_page(Some("Example.com"), "example.com"));
        assert!(!for_page(Some("other.com"), "example.com"));
        assert!(!for_page(None, "example.com"));
        assert!(!for_page(Some(""), "example.com"));
    }

    #[test]
    fn submitting_remembers_or_forgets() {
        let s = space();
        let saved = std::cell::RefCell::new(Vec::new());
        let forgot = std::cell::RefCell::new(Vec::new());
        let ok = submit("me", "pw", &s, true, None,
            |host, user, pw| { saved.borrow_mut().push((host.to_string(), user.to_string(), pw.to_string())); true },
            |_| true);
        assert!(ok);
        assert_eq!(saved.borrow().len(), 1);

        let ok = submit("new", "pw", &s, false, Some("old"), |_, _, _| true,
            |user| { forgot.borrow_mut().push(user.to_string()); true });
        assert!(ok);
        assert_eq!(*forgot.borrow(), vec!["new", "old"]);
    }

    #[test]
    fn an_empty_password_is_not_saved() {
        let s = space();
        let saved = std::cell::Cell::new(false);
        let ok = submit("me", "", &s, true, None, |_, _, _| { saved.set(true); true }, |_| true);
        assert!(ok);
        assert!(!saved.get());
    }
}

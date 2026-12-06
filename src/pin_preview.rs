//! Port of `Glance` in `PinPreview.swift`: what a page's title says is
//! waiting, beyond the "(3) ..." at its front. The card is a UI file.

use crate::unread;

/// Webmail that says its unread count inside its title.
pub const MAIL_HOSTS: &[&str] = &[
    "mail.google.com", "outlook.live.com", "outlook.office.com", "outlook.office365.com",
    "mail.proton.me", "app.fastmail.com", "mail.yahoo.com", "mail.zoho.com", "app.hey.com",
];

/// A mailbox's own unread marker, "Inbox (3) - me@x - Gmail": the count in
/// brackets, commas and dots and spaces taken out. Only for mail hosts, and
/// only after the front marker has been tried.
pub fn unread(title: &str, host: Option<&str>) -> Option<String> {
    if let Some(front) = unread::count(title) {
        return Some(front);
    }
    let host = host?.to_lowercase();
    if !MAIL_HOSTS.contains(&host.as_str()) {
        return None;
    }
    // The mailbox's own part, before the account and the site's name.
    let first = title.split(" - ").next().unwrap_or(title);
    let part = first.split(" \u{2014} ").next().unwrap_or(first);
    let open = part.find('(')?;
    let close = part[open..].find(')')? + open;
    let inside: String = part[open + 1..close]
        .chars()
        .filter(|c| !matches!(c, ',' | '.' | '\u{202F}' | ' '))
        .collect();
    unread::count(&format!("({})", inside))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_front_marker_wins_anywhere() {
        assert_eq!(unread("(3) WhatsApp", None), Some("3".into()));
        assert_eq!(unread("(5) Inbox - me - Gmail", Some("mail.google.com")), Some("5".into()));
    }

    #[test]
    fn mailboxes_are_read_from_their_own_part() {
        assert_eq!(unread("Inbox (1,234) - me@x.com - Gmail", Some("mail.google.com")), Some("99+".into()));
        assert_eq!(unread("Inbox (12) - me@x.com - Gmail", Some("mail.google.com")), Some("12".into()));
        assert_eq!(unread("Inbox (7) - me - Gmail", Some("example.com")), None);
    }

    #[test]
    fn nothing_to_read_is_none() {
        assert_eq!(unread("Inbox", Some("mail.google.com")), None);
        assert_eq!(unread("(Hello) - Gmail", Some("mail.google.com")), None);
    }
}

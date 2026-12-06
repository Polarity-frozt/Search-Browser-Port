//! Port of `BookmarksFile.swift`: the Netscape bookmarks page every browser
//! exports, read loosely and written the way Chrome writes it.

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Bookmark {
    Site { title: String, url: String },
    Folder { title: String, children: Vec<Bookmark> },
}

impl Bookmark {
    pub fn site(title: impl Into<String>, url: impl Into<String>) -> Self {
        Bookmark::Site { title: title.into(), url: url.into() }
    }
    pub fn folder(title: impl Into<String>, children: Vec<Bookmark>) -> Self {
        Bookmark::Folder { title: title.into(), children }
    }
    pub fn title(&self) -> &str {
        match self {
            Bookmark::Site { title, .. } | Bookmark::Folder { title, .. } => title,
        }
    }
}

enum Token {
    Heading { attrs: String, title: String },
    Link { attrs: String, title: String },
    ListOpen,
    ListClose,
}

/// One pass over the tags that matter.
fn tokens(text: &str) -> Vec<Token> {
    let lower = text.to_lowercase();
    let mut out = Vec::new();
    let mut i = 0;
    while i < text.len() {
        let Some(at) = lower[i..].find('<').map(|a| i + a) else { break };
        let tail = &lower[at..];
        let (closing, tag) = if tail.starts_with("</dl") {
            (true, "dl")
        } else if tail.starts_with("<dl") {
            (false, "dl")
        } else if tail.starts_with("<h3") {
            (false, "h3")
        } else if tail.starts_with("<a") {
            (false, "a")
        } else {
            i = at + 1;
            continue;
        };
        if tag == "dl" {
            let Some(gt) = text[at..].find('>') else { break };
            out.push(if closing { Token::ListClose } else { Token::ListOpen });
            i = at + gt + 1;
            continue;
        }
        let Some(gt) = text[at..].find('>') else { break };
        let gt = at + gt;
        let attrs = text[at + tag.len() + 1..gt].to_string();
        let close_tag = format!("</{}", tag);
        let Some(close) = lower[gt + 1..].find(&close_tag).map(|c| gt + 1 + c) else { break };
        let title = text[gt + 1..close].to_string();
        let Some(close_gt) = text[close..].find('>') else { break };
        out.push(if tag == "h3" {
            Token::Heading { attrs, title }
        } else {
            Token::Link { attrs, title }
        });
        i = close + close_gt + 1;
    }
    out
}

pub fn parse(text: &str) -> Vec<Bookmark> {
    parse_dropped(text).0
}

/// Also how many links were left out for not being web addresses.
pub fn parse_dropped(text: &str) -> (Vec<Bookmark>, usize) {
    let mut stack: Vec<(Option<String>, Vec<Bookmark>)> = Vec::new();
    let mut root: Vec<Bookmark> = Vec::new();
    let mut heading: Option<String> = None;
    let mut bar = false;
    let mut dropped = 0usize;

    fn append(stack: &mut [(Option<String>, Vec<Bookmark>)], root: &mut Vec<Bookmark>, node: Bookmark) {
        match stack.last_mut() {
            Some((_, nodes)) => nodes.push(node),
            None => root.push(node),
        }
    }

    fn close(stack: &mut Vec<(Option<String>, Vec<Bookmark>)>, root: &mut Vec<Bookmark>) {
        if let Some((title, nodes)) = stack.pop() {
            if let Some(title) = title {
                append(stack, root, Bookmark::folder(title, nodes));
            } else if stack.is_empty() {
                root.extend(nodes);
            } else {
                stack.last_mut().unwrap().1.extend(nodes);
            }
        }
    }

    for token in tokens(text) {
        match token {
            Token::Heading { attrs, title } => {
                heading = Some(clean(&title));
                bar = attribute(&attrs, "PERSONAL_TOOLBAR_FOLDER")
                    .map(|v| v.to_lowercase() == "true")
                    .unwrap_or(false);
            }
            Token::Link { attrs, title } => {
                if let Some(href) = attribute(&attrs, "HREF") {
                    match web_address(&href) {
                        Some(url) => {
                            let title = clean(&title);
                            let title = if title.is_empty() { host_of(&url).unwrap_or(href) } else { title };
                            append(&mut stack, &mut root, Bookmark::site(title, url));
                        }
                        None => dropped += 1,
                    }
                }
            }
            Token::ListOpen => {
                // Past a depth no one files at, a list's pages join the folder
                // that holds it, so a file nested without end can't be too deep.
                if stack.len() >= 64 {
                    stack.push((None, Vec::new()));
                } else if heading.is_none() && stack.is_empty() && root.is_empty() {
                    stack.push((None, Vec::new()));
                } else if bar && stack.len() <= 1 {
                    stack.push((None, Vec::new()));
                } else {
                    stack.push((Some(heading.clone().unwrap_or_else(|| "Folder".into())), Vec::new()));
                }
                heading = None;
                bar = false;
            }
            Token::ListClose => close(&mut stack, &mut root),
        }
    }
    // A file cut short: what was open still counts.
    while !stack.is_empty() {
        close(&mut stack, &mut root);
    }
    (root, dropped)
}

/// Only http and https, the scheme case-insensitive; path and query as
/// exported.
fn web_address(text: &str) -> Option<String> {
    let at = text.find("://")?;
    let scheme = &text[..at];
    let lower = scheme.to_lowercase();
    if lower != "http" && lower != "https" {
        return None;
    }
    Some(format!("{}{}", lower, &text[at..]))
}

fn host_of(url: &str) -> Option<String> {
    let rest = url.split_once("://").map(|(_, r)| r).unwrap_or(url);
    let authority = rest.split(['/', '?', '#']).next()?;
    let host = authority.rsplit_once('@').map(|(_, h)| h).unwrap_or(authority);
    let host = host.split(':').next()?;
    if host.is_empty() {
        None
    } else {
        Some(host.to_string())
    }
}

fn attribute(attrs: &str, name: &str) -> Option<String> {
    let lower = attrs.to_lowercase();
    let name = name.to_lowercase();
    let mut from = 0;
    while let Some(at) = lower[from..].find(&name).map(|a| from + a) {
        let after_name = at + name.len();
        let starts_ok = at == 0 || !lower.as_bytes()[at - 1].is_ascii_alphanumeric();
        let mut rest = &attrs[after_name..];
        let mut trimmed = rest.trim_start();
        if starts_ok && trimmed.starts_with('=') {
            trimmed = &trimmed[1..];
            trimmed = trimmed.trim_start();
            let value = if let Some(inner) = trimmed.strip_prefix('"') {
                inner.split('"').next().unwrap_or("")
            } else if let Some(inner) = trimmed.strip_prefix('\'') {
                inner.split('\'').next().unwrap_or("")
            } else {
                trimmed.split(|c: char| c.is_whitespace() || c == '>').next().unwrap_or("")
            };
            return Some(decode(value));
        }
        rest = "";
        let _ = rest;
        from = after_name;
    }
    None
}

/// A title without any markup left in it, its entities decoded.
pub fn clean(text: &str) -> String {
    let mut bare = String::new();
    let mut inside = false;
    for c in text.chars() {
        match c {
            '<' => inside = true,
            '>' => inside = false,
            c if !inside => bare.push(c),
            _ => {}
        }
    }
    decode(&bare).trim().to_string()
}

pub fn decode(text: &str) -> String {
    if !text.contains('&') {
        return text.to_string();
    }
    let mut out = text.to_string();
    for (entity, character) in [
        ("&lt;", "<"),
        ("&gt;", ">"),
        ("&quot;", "\""),
        ("&#39;", "'"),
        ("&apos;", "'"),
        ("&nbsp;", " "),
    ] {
        out = replace_ci(&out, entity, character);
    }
    // Numbered ones, then the ampersand itself last, so "&amp;lt;" stays "&lt;".
    let mut numbered: Vec<(usize, usize, char)> = Vec::new();
    let bytes: Vec<char> = out.chars().collect();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == '&' && i + 3 < bytes.len() && bytes[i + 1] == '#' {
            let mut j = i + 2;
            let hex = bytes[j] == 'x' || bytes[j] == 'X';
            if hex {
                j += 1;
            }
            let start = j;
            while j < bytes.len() && bytes[j].is_ascii_hexdigit() {
                j += 1;
            }
            if j > start && j < bytes.len() && bytes[j] == ';' {
                let digits: String = bytes[start..j].iter().collect();
                if let Ok(code) = u32::from_str_radix(&digits, if hex { 16 } else { 10 }) {
                    if let Some(scalar) = char::from_u32(code) {
                        let before: String = bytes[..i].iter().collect();
                        numbered.push((before.chars().count(), j - i + 1, scalar));
                    }
                }
            }
            i = j;
        } else {
            i += 1;
        }
    }
    for (at, len, scalar) in numbered.into_iter().rev() {
        let chars: Vec<char> = out.chars().collect();
        let mut next: String = chars[..at].iter().collect();
        next.push(scalar);
        next.extend(chars[at + len..].iter());
        out = next;
    }
    replace_ci(&out, "&amp;", "&")
}

fn replace_ci(text: &str, from: &str, to: &str) -> String {
    let lower = text.to_lowercase();
    let from_lower = from.to_lowercase();
    let mut out = String::new();
    let mut i = 0;
    while let Some(at) = lower[i..].find(&from_lower).map(|a| i + a) {
        out.push_str(&text[i..at]);
        out.push_str(to);
        i = at + from.len();
    }
    out.push_str(&text[i..]);
    out
}

/// A profile's bookmarks as a bookmarks page, as Chrome writes its own:
/// the top level in a "Bookmarks bar" folder marked PERSONAL_TOOLBAR_FOLDER,
/// which `parse` lifts back to the top.
pub fn html(roots: &[Bookmark]) -> String {
    fn escape(text: &str) -> String {
        text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
    }
    let mut out = String::from(
        "<!DOCTYPE NETSCAPE-Bookmark-file-1>\n\
         <!-- This is an automatically generated file.\n     \
         It will be read and overwritten.\n     DO NOT EDIT! -->\n\
         <META HTTP-EQUIV=\"Content-Type\" CONTENT=\"text/html; charset=UTF-8\">\n\
         <TITLE>Bookmarks</TITLE>\n<H1>Bookmarks</H1>\n<DL><p>\n",
    );
    fn line(out: &mut String, depth: usize, text: &str) {
        out.push_str(&"    ".repeat(depth));
        out.push_str(text);
        out.push('\n');
    }
    fn write(out: &mut String, nodes: &[Bookmark], depth: usize) {
        for node in nodes {
            match node {
                Bookmark::Site { title, url } => {
                    line(out, depth, &format!("<DT><A HREF=\"{}\">{}</A>", escape(url), escape(title)))
                }
                Bookmark::Folder { title, children } => {
                    line(out, depth, &format!("<DT><H3>{}</H3>", escape(title)));
                    line(out, depth, "<DL><p>");
                    write(out, children, depth + 1);
                    line(out, depth, "</DL><p>");
                }
            }
        }
    }
    line(&mut out, 1, "<DT><H3 PERSONAL_TOOLBAR_FOLDER=\"true\">Bookmarks bar</H3>");
    line(&mut out, 1, "<DL><p>");
    write(&mut out, roots, 2);
    line(&mut out, 1, "</DL><p>");
    out.push_str("</DL><p>\n");
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const PAGE: &str = r#"<!DOCTYPE NETSCAPE-Bookmark-file-1>
<DL><p>
    <DT><H3>Dev</H3>
    <DL><p>
        <DT><A HREF="https://rust-lang.org/">Rust</A>
        <DT><A HREF="javascript:alert(1)">Bookmarklet</A>
        <DT><H3>Inside</H3>
        <DL><p>
            <DT><A HREF="HTTPS://example.com/x?q=1">Example &amp; more</A>
        </DL><p>
    </DL><p>
    <DT><A HREF="https://loose.example/">Loose</A>
</DL><p>"#;

    #[test]
    fn nested_lists_become_folders() {
        let (found, dropped) = parse_dropped(PAGE);
        assert_eq!(dropped, 1);
        assert_eq!(found.len(), 2);
        match &found[0] {
            Bookmark::Folder { title, children } => {
                assert_eq!(title, "Dev");
                assert_eq!(children.len(), 2);
                assert_eq!(children[0], Bookmark::site("Rust", "https://rust-lang.org/"));
                match &children[1] {
                    Bookmark::Folder { title, children } => {
                        assert_eq!(title, "Inside");
                        assert_eq!(children[0].title(), "Example & more");
                    }
                    other => panic!("{:?}", other),
                }
            }
            other => panic!("{:?}", other),
        }
        assert_eq!(found[1], Bookmark::site("Loose", "https://loose.example/"));
    }

    #[test]
    fn the_toolbar_folder_lifts_to_the_top() {
        let text = r#"<DL><p>
            <DT><H3 PERSONAL_TOOLBAR_FOLDER="true">Bookmarks bar</H3>
            <DL><p><DT><A HREF="https://kept.example/">Kept</A></DL><p>
        </DL><p>"#;
        let found = parse(text);
        assert_eq!(found, vec![Bookmark::site("Kept", "https://kept.example/")]);
    }

    #[test]
    fn only_web_addresses_are_kept_and_schemes_are_lowered() {
        assert_eq!(web_address("HTTPS://example.com/A"), Some("https://example.com/A".into()));
        assert_eq!(web_address("file:///C:/x"), None);
        assert_eq!(web_address("nope"), None);
    }

    #[test]
    fn entities_are_decoded_amp_last() {
        assert_eq!(decode("&lt;b&gt; &amp;lt;"), "<b> &lt;");
        assert_eq!(decode("&#65;&#x42;"), "AB");
        assert_eq!(decode("a&amp;b"), "a&b");
    }

    #[test]
    fn empty_titles_take_the_host() {
        let text = r#"<DL><DT><A HREF="https://www.example.com/x"> </A></DL>"#;
        assert_eq!(parse(text), vec![Bookmark::site("www.example.com", "https://www.example.com/x")]);
    }

    #[test]
    fn written_pages_read_back_the_same() {
        let roots = vec![
            Bookmark::site("A & B", "https://a.example/?x=1&y=2"),
            Bookmark::folder("Folder", vec![Bookmark::site("C", "https://c.example/")]),
        ];
        let page = html(&roots);
        assert_eq!(parse(&page), roots);
    }

    #[test]
    fn a_file_cut_short_keeps_what_was_open() {
        let text = r#"<DL><DT><H3>Open</H3><DL><DT><A HREF="https://x.example/">X</A>"#;
        assert_eq!(parse(text), vec![Bookmark::folder("Open", vec![Bookmark::site("X", "https://x.example/")])]);
    }
}

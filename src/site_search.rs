//! Port of the matching in `SiteSearch.swift`: search a site from the
//! address field - "red" offers "Search Reddit". The learned-site fetching
//! and OpenSearch reading are macOS-bound and stubbed.

use crate::engine::Engine;
use crate::keyword::accepts;
use crate::registrable;

const MARK: &str = "SEARCHWORDS";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SearchSite {
    pub name: String,
    /// The site, without its www.
    pub host: String,
    /// Where the words go: http or https, %s once.
    pub template: String,
    /// Other beginnings that name it: "yt" for YouTube.
    pub aliases: Vec<String>,
}

impl SearchSite {
    pub fn new(name: impl Into<String>, host: impl Into<String>, template: impl Into<String>, aliases: &[&str]) -> Self {
        SearchSite {
            name: name.into(),
            host: host.into(),
            template: template.into(),
            aliases: aliases.iter().map(|a| a.to_string()).collect(),
        }
    }

    pub fn url_for(&self, words: &str) -> Option<String> {
        Engine::url_for(words, &self.template)
    }
}

/// The built-in list, as the original has it (addresses checked by hand).
pub fn built_in() -> Vec<SearchSite> {
    vec![
        SearchSite::new("Google", "google.com", "https://www.google.com/search?q=%s", &[]),
        SearchSite::new("Reddit", "reddit.com", "https://www.reddit.com/search/?q=%s", &[]),
        SearchSite::new("YouTube", "youtube.com", "https://www.youtube.com/results?search_query=%s", &["yt"]),
        SearchSite::new("X", "x.com", "https://x.com/search?q=%s", &["twitter"]),
        SearchSite::new("ChatGPT", "chatgpt.com", "https://chatgpt.com/?q=%s", &["gpt", "openai"]),
        SearchSite::new("Claude", "claude.ai", "https://claude.ai/new?q=%s", &[]),
        SearchSite::new("Perplexity", "perplexity.ai", "https://www.perplexity.ai/search?q=%s", &[]),
        SearchSite::new("Wikipedia", "wikipedia.org", "https://en.wikipedia.org/w/index.php?search=%s", &["wiki"]),
        SearchSite::new("GitHub", "github.com", "https://github.com/search?q=%s", &["gh"]),
        SearchSite::new("Stack Overflow", "stackoverflow.com", "https://stackoverflow.com/search?q=%s", &["so"]),
        SearchSite::new("MDN", "developer.mozilla.org", "https://developer.mozilla.org/search?q=%s", &[]),
        SearchSite::new("Amazon", "amazon.com", "https://www.amazon.com/s?k=%s", &[]),
        SearchSite::new("Google Maps", "google.com/maps", "https://www.google.com/maps/search/%s", &["maps"]),
        SearchSite::new("IMDb", "imdb.com", "https://www.imdb.com/find/?q=%s", &[]),
        SearchSite::new("Spotify", "open.spotify.com", "https://open.spotify.com/search/%s", &[]),
        SearchSite::new("Figma Community", "figma.com/community", "https://www.figma.com/community/search?resource_type=mixed&sort_by=relevancy&query=%s", &[]),
    ]
}

/// The site the words typed so far begin the name of, if any.
///
/// `keywords`: (keyword, template) pairs from Settings. `visits`: how often
/// each site has been visited, asked once per candidate only when the choice
/// needs it.
pub fn match_site(
    typed: &str,
    built_in: &[SearchSite],
    learned: &[SearchSite],
    keywords: &[(String, String)],
    learned_too: bool,
    visits: impl Fn(&SearchSite) -> u32,
) -> Option<SearchSite> {
    let word: String = typed.to_lowercase().split_whitespace().collect::<Vec<_>>().join(" ");
    if word.chars().count() < 2 || word.contains('/') {
        return None;
    }
    let spaced = word.contains(' ');
    let names = |site: &SearchSite| -> Vec<String> {
        if spaced {
            if site.name.contains(' ') {
                vec![site.name.to_lowercase()]
            } else {
                vec![]
            }
        } else {
            let host = site.host.strip_prefix("www.").unwrap_or(&site.host);
            let mut out = vec![site.name.to_lowercase().replace(' ', ""), host.to_string()];
            out.extend(site.aliases.iter().cloned());
            out
        }
    };

    #[derive(Clone)]
    struct Found {
        site: SearchSite,
        length: usize,
        whole: bool,
        built_in: bool,
    }

    let mut found: Vec<Found> = Vec::new();
    for site in built_in {
        let fits: Vec<String> = names(site).into_iter().filter(|n| n.starts_with(&word)).collect();
        let Some(length) = fits.iter().map(|n| n.chars().count()).min() else { continue };
        found.push(Found { site: site.clone(), length, whole: fits.iter().any(|n| *n == word), built_in: true });
    }
    for (keyword, template) in keywords {
        if !accepts(template) {
            continue;
        }
        let key = keyword.trim().to_lowercase();
        let host = Engine::bare_host(template).unwrap_or_else(|| template.clone());
        let name = host
            .split('.')
            .next()
            .map(|h| {
                let mut chars = h.chars();
                match chars.next() {
                    Some(first) => first.to_uppercase().collect::<String>() + &chars.as_str().to_lowercase(),
                    None => key.clone(),
                }
            })
            .unwrap_or_else(|| key.clone());
        let site = SearchSite { name, host, template: template.clone(), aliases: vec![key] };
        let fits: Vec<String> = names(&site).into_iter().filter(|n| n.starts_with(&word)).collect();
        let Some(length) = fits.iter().map(|n| n.chars().count()).min() else { continue };
        found.push(Found { site, length, whole: fits.iter().any(|n| *n == word), built_in: true });
    }
    if learned_too && !spaced {
        for site in learned {
            if site.host.starts_with(&word) {
                let label = site.host.split('.').next().unwrap_or(&site.host).to_string();
                // Measured by its whole address, so a built-in name as short
                // stays first; named whole by it or by its first part.
                found.push(Found {
                    site: site.clone(),
                    length: site.host.chars().count(),
                    whole: word == site.host || word == label,
                    built_in: false,
                });
            }
        }
    }
    if found.len() <= 1 {
        return found.into_iter().next().map(|f| f.site);
    }
    let had_whole = found.iter().any(|f| f.whole);
    let pool: Vec<Found> = if had_whole { found.into_iter().filter(|f| f.whole).collect() } else { found };
    // History is read only when it has something to decide.
    let counts: std::collections::HashMap<String, u32> =
        pool.iter().map(|f| (f.site.host.clone(), visits(&f.site))).collect();
    let count = |f: &Found| counts.get(&f.site.host).copied().unwrap_or(0);
    let mut ranked = pool.clone();
    ranked.sort_by(|a, b| {
        if a.built_in != b.built_in {
            return if a.built_in { std::cmp::Ordering::Less } else { std::cmp::Ordering::Greater };
        }
        if a.length != b.length {
            return a.length.cmp(&b.length);
        }
        count(b).cmp(&count(a))
    });
    let first = ranked.first()?.clone();
    // Ten visits at least, and three times the other's: a habit, not a page
    // seen once. Never over a site the words name whole.
    if !had_whole {
        if let Some(busiest) = ranked.iter().max_by_key(|f| count(f)) {
            if count(busiest) >= 10 && count(busiest) >= 3 * count(&first) {
                return Some(busiest.site.clone());
            }
        }
    }
    Some(first.site)
}

/// A host without its www.
pub fn bare(host: &str) -> String {
    let first = host.split('/').next().unwrap_or(host);
    first.strip_prefix("www.").unwrap_or(first).to_string()
}

/// An address's host, without its www - a template's with its %s filled.
pub fn site_host(address: &str) -> Option<String> {
    let filled = address.replace("%s", "x");
    let (scheme, rest) = filled.split_once("://")?;
    let scheme = scheme.to_lowercase();
    if !(scheme == "http" || scheme == "https") {
        return None;
    }
    let authority = rest.split(['/', '?', '#']).next()?;
    let host = authority.rsplit_once('@').map(|(_, h)| h).unwrap_or(authority);
    let host = host.split(':').next()?.to_lowercase();
    if host.is_empty() {
        None
    } else {
        Some(host.strip_prefix("www.").unwrap_or(&host).to_string())
    }
}

/// `address` is on the same site as `host` - the same registrable domain, so
/// foo.github.io can't name github.io.
pub fn same_site(address: &str, host: &str, is_suffix: &dyn Fn(&str) -> bool) -> bool {
    let Some(other) = site_host(address) else { return false };
    let mine = bare(host);
    other == mine || registrable::domain_of(&other, Some(is_suffix)) == registrable::domain_of(&mine, Some(is_suffix))
}

/// Where a template puts the words, to find them again in an address.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Shape {
    pub host: String,
    pub port: Option<u16>,
    pub path: String,
    /// The query item that holds them, or None when the path ends with them.
    pub item: Option<String>,
}

impl Shape {
    pub fn new(template: &str) -> Option<Shape> {
        let with = template.replace("%s", MARK);
        let (scheme, rest) = with.split_once("://")?;
        let scheme = scheme.to_lowercase();
        let authority_end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
        let authority = &rest[..authority_end];
        let (host, port) = split_authority(authority);
        let host = host.to_lowercase();
        let host = host.strip_prefix("www.").unwrap_or(&host).to_string();
        let port = nonstandard_port(&scheme, port);
        let after = &rest[authority_end..];
        let (path, query) = match after.split_once('?') {
            Some((path, query)) => (path, Some(query)),
            None => (after, None),
        };
        if let Some(query) = query {
            for pair in query.split('&') {
                let (name, value) = pair.split_once('=').unwrap_or((pair, ""));
                if value == MARK {
                    return Some(Shape { host, port, path: path.to_string(), item: Some(name.to_string()) });
                }
            }
        }
        if let Some(head) = path.strip_suffix(MARK) {
            return Some(Shape { host, port, path: head.to_string(), item: None });
        }
        None
    }

    pub fn words(&self, url: &str) -> Option<String> {
        let (scheme, rest) = url.split_once("://")?;
        let scheme = scheme.to_lowercase();
        let authority_end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
        let (host, port) = split_authority(&rest[..authority_end]);
        let host = host.to_lowercase();
        let host = host.strip_prefix("www.").unwrap_or(&host).to_string();
        if host != self.host || nonstandard_port(&scheme, port) != self.port {
            return None;
        }
        let after = &rest[authority_end..];
        let (path, query) = match after.split_once('?') {
            Some((path, query)) => (path, Some(query)),
            None => (after, None),
        };
        if let Some(item) = &self.item {
            if !(path == self.path || path == format!("{}/", self.path) || self.path == format!("{}/", path)) {
                return None;
            }
            for pair in query?.split('&') {
                let (name, value) = pair.split_once('=').unwrap_or((pair, ""));
                if name == item {
                    // A form's own submit writes spaces as +.
                    return percent_decode(&value.replace('+', " "));
                }
            }
            return None;
        }
        let rest = path.strip_prefix(&self.path)?;
        if rest.is_empty() || rest.contains('/') {
            return None;
        }
        percent_decode(rest)
    }
}

fn split_authority(authority: &str) -> (&str, Option<u16>) {
    let authority = authority.rsplit_once('@').map(|(_, h)| h).unwrap_or(authority);
    if authority.starts_with('[') {
        if let Some(at) = authority.find(']') {
            let port = authority[at + 1..].strip_prefix(':').and_then(|p| p.parse().ok());
            return (&authority[..=at], port);
        }
        return (authority, None);
    }
    match authority.rsplit_once(':') {
        Some((host, port)) if port.chars().all(|c| c.is_ascii_digit()) && !port.is_empty() => {
            (host, port.parse().ok())
        }
        _ => (authority, None),
    }
}

/// An explicit default port is the same as leaving it off.
fn nonstandard_port(scheme: &str, port: Option<u16>) -> Option<u16> {
    let port = port?;
    if (scheme == "http" && port == 80) || (scheme == "https" && port == 443) {
        None
    } else {
        Some(port)
    }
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

    fn suffix(s: &str) -> bool {
        matches!(s, "com" | "org" | "uk" | "co.uk" | "github.io" | "io")
    }

    #[test]
    fn a_template_shows_where_the_words_go() {
        let shape = Shape::new("https://www.reddit.com/search/?q=%s").unwrap();
        assert_eq!(shape.host, "reddit.com");
        assert_eq!(shape.item.as_deref(), Some("q"));
        assert_eq!(shape.path, "/search/");
        let shape = Shape::new("https://www.youtube.com/results?search_query=%s").unwrap();
        assert_eq!(shape.words("https://www.youtube.com/results?search_query=lo+fi"), Some("lo fi".into()));
        let shape = Shape::new("https://example.com/tag/%s").unwrap();
        assert_eq!(shape.words("https://example.com/tag/rust"), Some("rust".into()));
        assert_eq!(shape.words("https://example.com/tag/a/b"), None);
        assert_eq!(shape.words("https://other.com/tag/rust"), None);
    }

    #[test]
    fn ports_and_paths_are_kept_apart() {
        let shape = Shape::new("https://example.com:8443/find?q=%s").unwrap();
        assert_eq!(shape.port, Some(8443));
        assert_eq!(shape.words("https://example.com:8443/find?q=x"), Some("x".into()));
        assert_eq!(shape.words("https://example.com/find?q=x"), None);
    }

    #[test]
    fn matching_prefers_whole_then_shortest() {
        let sites = built_in();
        assert_eq!(match_site("red", &sites, &[], &[], true, |_| 0).unwrap().name, "Reddit");
        assert_eq!(match_site("yt", &sites, &[], &[], true, |_| 0).unwrap().name, "YouTube");
        // "goo" is Google, not Google Maps.
        assert_eq!(match_site("goo", &sites, &[], &[], true, |_| 0).unwrap().name, "Google");
        assert_eq!(match_site("google m", &sites, &[], &[], true, |_| 0).unwrap().name, "Google Maps");
        assert_eq!(match_site("red panda", &sites, &[], &[], true, |_| 0), None);
        assert_eq!(match_site("x", &sites, &[], &[], true, |_| 0), None);
    }

    #[test]
    fn a_habit_can_win_over_a_shorter_name() {
        let sites = vec![
            SearchSite::new("Alpha", "alpha.com", "https://alpha.com/?q=%s", &[]),
            SearchSite::new("Alp", "alp.com", "https://alp.com/?q=%s", &[]),
        ];
        let visits = |site: &SearchSite| if site.host == "alpha.com" { 30 } else { 1 };
        // "alp" names Alp whole, so the habit doesn't take it.
        assert_eq!(match_site("alp", &sites, &[], &[], true, visits).unwrap().name, "Alp");
        // "alph" names neither whole: the habit wins.
        assert_eq!(match_site("alph", &sites, &[], &[], true, visits).unwrap().name, "Alpha");
    }

    #[test]
    fn learned_sites_match_by_address_only() {
        let learned = vec![SearchSite::new("Bank", "bank.example", "https://bank.example/?q=%s", &[])];
        let sites = built_in();
        assert_eq!(match_site("bank", &sites, &learned, &[], true, |_| 0).unwrap().host, "bank.example");
        assert_eq!(match_site("bank", &sites, &learned, &[], false, |_| 0), None);
    }

    #[test]
    fn keywords_join_the_list() {
        let sites = built_in();
        let keywords = vec![("zz".to_string(), "https://zz.example/?q=%s".to_string())];
        let found = match_site("zz", &sites, &[], &keywords, true, |_| 0).unwrap();
        assert_eq!(found.host, "zz.example");
    }

    #[test]
    fn site_hosts_and_same_site() {
        assert_eq!(site_host("https://www.example.com/x"), Some("example.com".into()));
        assert_eq!(site_host("not an address"), None);
        assert!(same_site("https://sub.example.com/", "example.com", &suffix));
        assert!(!same_site("https://foo.github.io/", "github.io", &suffix));
        assert!(same_site("https://foo.github.io/", "foo.github.io", &suffix));
    }
}

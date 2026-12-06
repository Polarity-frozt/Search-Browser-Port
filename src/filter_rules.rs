//! Port of `FilterRules.swift`: uBlock Origin / Adblock Plus filter text
//! turned into the rule lists WebKit could compile - here kept as data, for
//! whatever enforcement layer consumes them.

use std::collections::BTreeSet;

pub const CHUNK_LIMIT: usize = 150_000;
pub const MAX_CHUNKS: usize = 8;
pub const SELECTORS_PER_RULE: usize = 1_000;

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Trigger {
    pub url_filter: Option<String>,
    pub url_filter_case_sensitive: bool,
    pub top_url_filter_case_sensitive: bool,
    pub if_domain: Vec<String>,
    pub unless_domain: Vec<String>,
    /// "third-party" or "first-party".
    pub load_type: Option<String>,
    pub resource_type: Vec<String>,
    pub if_top_url: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    Block,
    IgnorePreviousRules,
    CssDisplayNone(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rule {
    pub trigger: Trigger,
    pub action: Action,
}

/// Order matters because an exception resets everything before it in the
/// custom list. Cosmetic exceptions run before network blocks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Generic,
    GenericException,
    Site,
    CosmeticException,
    Block,
    Exception,
}

impl Kind {
    const ALL: [Kind; 6] =
        [Kind::Generic, Kind::GenericException, Kind::Site, Kind::CosmeticException, Kind::Block, Kind::Exception];

    fn at(self) -> usize {
        match self {
            Kind::Generic => 0,
            Kind::GenericException => 1,
            Kind::Site => 2,
            Kind::CosmeticException => 3,
            Kind::Block => 4,
            Kind::Exception => 5,
        }
    }

    fn is_exception(self) -> bool {
        matches!(self, Kind::GenericException | Kind::CosmeticException | Kind::Exception)
    }
}

/// The result: the rule chunks, how many rules, how many lines skipped.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Converted {
    pub chunks: Vec<Vec<Rule>>,
    pub count: usize,
    pub skipped: usize,
}

pub fn convert(text: &str) -> Converted {
    let mut groups: Vec<Vec<Rule>> = vec![Vec::new(); 6];
    let mut generic: Vec<String> = Vec::new();
    let mut count = 0usize;
    let mut skipped = 0usize;
    let lines: Vec<&str> = text.split(['\n', '\r']).filter(|l| !l.is_empty()).collect();

    // Reserve room for every exception in each chunk before adding any
    // blocking rules. Keep at least one slot for a blocking rule.
    let mut exceptions = 0usize;
    for raw in &lines {
        let line = raw.trim();
        if !line.starts_with("@@") {
            continue;
        }
        let mut taken = None;
        if !is_unsupported_cosmetic(line) && !line.contains("##") {
            if let Some((kind, rules)) = network(line) {
                if rules.len() < CHUNK_LIMIT.saturating_sub(exceptions) {
                    taken = Some((kind, rules));
                }
            }
        }
        match taken {
            Some((kind, rules)) => {
                exceptions += rules.len();
                groups[kind.at()].extend(rules);
            }
            None => skipped += 1,
        }
    }

    let capacity = CHUNK_LIMIT - exceptions.min(CHUNK_LIMIT);
    let limit = capacity * MAX_CHUNKS;
    for raw in &lines {
        let line = raw.trim();
        if line.is_empty()
            || line.starts_with('!')
            || line.starts_with("@@")
            || (line.starts_with('[') && line.to_lowercase().starts_with("[adblock"))
        {
            continue;
        }
        if !(count < limit || (!generic.is_empty() && generic.len() < SELECTORS_PER_RULE)) {
            skipped += 1;
            continue;
        }
        if is_unsupported_cosmetic(line) {
            skipped += 1;
        } else if let Some(at) = line.find("##") {
            let sites = &line[..at];
            let selector = line[at + 2..].trim();
            if !supported_selector(selector) {
                skipped += 1;
                continue;
            }
            if sites.is_empty() {
                if generic.len() == SELECTORS_PER_RULE {
                    groups[Kind::Generic.at()].push(cosmetic(&generic.join(", "), &[], &[]));
                    generic.clear();
                }
                if generic.is_empty() {
                    count += 1;
                }
                generic.push(selector.to_string());
            } else if count < limit {
                match domains(sites, ',') {
                    Some((includes, excludes)) => {
                        groups[Kind::Site.at()].push(cosmetic(selector, &includes, &excludes));
                        count += 1;
                    }
                    None => skipped += 1,
                }
            } else {
                skipped += 1;
            }
        } else if let Some((kind, rules)) = network(line) {
            if rules.len() <= limit.saturating_sub(count) {
                count += rules.len();
                groups[kind.at()].extend(rules);
            } else {
                skipped += 1;
            }
        } else {
            skipped += 1;
        }
    }
    if !generic.is_empty() {
        groups[Kind::Generic.at()].push(cosmetic(&generic.join(", "), &[], &[]));
    }
    if count + exceptions == 0 {
        return Converted { chunks: Vec::new(), count: 0, skipped };
    }

    let chunk_count = 1.max((count + capacity - 1) / capacity.max(1));
    let mut offsets = [0usize; 6];
    let mut chunks = Vec::new();
    for _ in 0..chunk_count {
        let mut available = capacity;
        let mut chunk: Vec<Rule> = Vec::new();
        for kind in Kind::ALL {
            let index = kind.at();
            if kind.is_exception() {
                chunk.extend(groups[index].iter().cloned());
            } else {
                let start = offsets[index];
                let end = groups[index].len().min(start + available);
                chunk.extend(groups[index][start..end].iter().cloned());
                offsets[index] = end;
                available -= end - start;
            }
        }
        chunks.push(chunk);
    }
    Converted { chunks, count: count + exceptions, skipped }
}

pub fn is_unsupported_cosmetic(line: &str) -> bool {
    ["#@#", "#?#", "#$#", "#%#", "#@?#", "#@$#", "#@%#"].iter().any(|s| line.contains(s))
}

pub fn supported_selector(selector: &str) -> bool {
    const UNSUPPORTED: &[&str] = &[
        ":has-text(", ":contains(", ":matches-", ":upward(", ":xpath(", ":min-text-length(",
        ":watch-attr(", ":remove(", ":style(", ":nth-ancestor(", ":contains-", ":-abp-",
    ];
    !selector.is_empty()
        && !selector.starts_with("+js")
        && !selector.starts_with('^')
        && !UNSUPPORTED.iter().any(|u| selector.to_lowercase().contains(u))
}

fn cosmetic(selector: &str, includes: &[String], excludes: &[String]) -> Rule {
    Rule {
        trigger: Trigger {
            url_filter: Some(".*".into()),
            if_domain: includes.to_vec(),
            unless_domain: excludes.to_vec(),
            ..Default::default()
        },
        action: Action::CssDisplayNone(selector.to_string()),
    }
}

fn domains(text: &str, separator: char) -> Option<(Vec<String>, Vec<String>)> {
    let mut includes: Vec<String> = Vec::new();
    let mut excludes: Vec<String> = Vec::new();
    for item in text.to_lowercase().split(separator) {
        let negated = item.starts_with('~');
        let host = if negated { &item[1..] } else { item };
        if !valid_domain(host) {
            return None;
        }
        // WebKit's "*" means the domain and its subdomains.
        if negated {
            excludes.push(format!("*{}", host));
        } else {
            includes.push(format!("*{}", host));
        }
    }
    if !includes.is_empty() && !excludes.is_empty() {
        return None;
    }
    Some((includes, excludes))
}

fn valid_domain(host: &str) -> bool {
    !host.is_empty()
        && !host.starts_with('.')
        && !host.ends_with('.')
        && !host.contains("..")
        && host
            .chars()
            .all(|c| c.is_ascii() && (c.is_ascii_alphanumeric() || ".-_".contains(c)))
}

fn resource_types(option: &str) -> Option<&'static [&'static str]> {
    Some(match option {
        "script" => &["script"],
        "image" => &["image"],
        "stylesheet" => &["style-sheet"],
        "font" => &["font"],
        "media" => &["media"],
        "xmlhttprequest" | "xhr" => &["raw", "fetch"],
        "subdocument" => &["child-document"],
        "popup" => &["popup"],
        "websocket" => &["websocket"],
        "other" => &["other"],
        "ping" => &["ping"],
        _ => return None,
    })
}

fn network(line: &str) -> Option<(Kind, Vec<Rule>)> {
    let exception = line.starts_with("@@");
    let filter = if exception { &line[2..] } else { line };
    let regex_end = if filter.starts_with('/') { filter.rfind('/') } else { None };
    let split_from = regex_end.map(|at| at + 1).unwrap_or(0);
    let option_start = filter[split_from..].find('$').map(|at| split_from + at);
    let pattern = &filter[..option_start.unwrap_or(filter.len())];
    let options: Vec<String> = option_start
        .map(|at| filter[at + 1..].to_lowercase().split(',').map(str::to_string).collect())
        .unwrap_or_default();
    let patterns = patterns(pattern, exception)?;

    let mut trigger = Trigger::default();
    let mut types: BTreeSet<String> = BTreeSet::new();
    let mut scope: Option<Kind> = None;
    for option in &options {
        match option.as_str() {
            "third-party" | "3p" => {
                if trigger.load_type.is_some() {
                    return None;
                }
                trigger.load_type = Some("third-party".into());
            }
            "~third-party" | "1p" => {
                if trigger.load_type.is_some() {
                    return None;
                }
                trigger.load_type = Some("first-party".into());
            }
            "match-case" => trigger.url_filter_case_sensitive = true,
            "important" => {}
            "document" | "elemhide" | "generichide" => {
                if !exception || scope.is_some() {
                    return None;
                }
                scope = Some(match option.as_str() {
                    "document" => Kind::Exception,
                    "elemhide" => Kind::CosmeticException,
                    _ => Kind::GenericException,
                });
            }
            value if value.starts_with("domain=") => {
                if !trigger.if_domain.is_empty() || !trigger.unless_domain.is_empty() {
                    return None;
                }
                let (includes, excludes) = domains(&value[7..], '|')?;
                if trigger.if_domain.is_empty() {
                    trigger.if_domain = includes;
                }
                if trigger.unless_domain.is_empty() {
                    trigger.unless_domain = excludes;
                }
            }
            other => {
                let mapped = resource_types(other)?;
                types.extend(mapped.iter().map(|s| s.to_string()));
            }
        }
    }

    let action = if exception { Action::IgnorePreviousRules } else { Action::Block };
    if let Some(scope) = scope {
        // WebKit accepts only one top-level URL/domain condition.
        if !types.is_empty()
            || !trigger.if_domain.is_empty()
            || !trigger.unless_domain.is_empty()
            || trigger.load_type.is_some()
        {
            return None;
        }
        if trigger.url_filter_case_sensitive {
            trigger.url_filter_case_sensitive = false;
            trigger.top_url_filter_case_sensitive = true;
        }
        trigger.url_filter = Some(".*".into());
        trigger.if_top_url = patterns;
        return Some((scope, vec![Rule { trigger, action }]));
    }
    if !types.is_empty() {
        trigger.resource_type = types.into_iter().collect();
    }
    let kind = if exception { Kind::Exception } else { Kind::Block };
    let rules = patterns
        .iter()
        .map(|p| Rule {
            trigger: Trigger { url_filter: Some(p.clone()), ..trigger.clone() },
            action: action.clone(),
        })
        .collect();
    Some((kind, rules))
}

fn patterns(filter: &str, exception: bool) -> Option<Vec<String>> {
    if filter.is_empty() || !filter.bytes().all(|b| (32..=126).contains(&b)) {
        return None;
    }
    let count = filter.chars().count();
    if count > 2 && filter.starts_with('/') && filter.ends_with('/') {
        let regex = &filter[1..filter.len() - 1];
        return if supported_regex(regex) { Some(vec![regex.to_string()]) } else { None };
    }
    let mut rest = filter;
    let mut prefix = String::new();
    let mut host_length = 0usize;
    let mut domain_only = false;
    if let Some(after) = rest.strip_prefix("||") {
        rest = after;
        let host_end = rest
            .find(|c: char| !(c.is_ascii_alphanumeric() || ".-_*".contains(c)))
            .unwrap_or(rest.len());
        let host = &rest[..host_end];
        if !host.chars().any(|c| c.is_ascii_alphanumeric()) || !valid_domain(&host.replace('*', "x")) {
            return None;
        }
        host_length = host.chars().count();
        // A block for a whole domain (`||host^`) takes a short pattern.
        domain_only = &rest[host_length..] == "^";
        prefix = if domain_only && !exception {
            r"^[a-z]+://([^/?#]*[.@])?".to_string()
        } else {
            r"^[a-z][a-z0-9+.\-]*://([^/?#@]+@)?([^/:?#@]+\.)?".to_string()
        };
    } else if let Some(after) = rest.strip_prefix('|') {
        rest = after;
        prefix = "^".into();
    }
    let anchored_end = rest.ends_with('|');
    if anchored_end {
        rest = &rest[..rest.len() - 1];
    }
    if rest.is_empty() || rest.contains('|') {
        return None;
    }
    let trailing_separator = rest.ends_with('^');
    if trailing_separator {
        rest = &rest[..rest.len() - 1];
    }
    if !rest.chars().any(|c| c != '*' && c != '^') {
        return None;
    }
    const SEPARATOR: &str = r"[^A-Za-z0-9_.%\-]";
    let mut pattern = prefix;
    let mut wildcard = false;
    for (offset, character) in rest.chars().enumerate() {
        match character {
            '*' => {
                if !wildcard {
                    pattern.push_str(if offset < host_length { "[^/:?#@]*" } else { ".*" });
                }
            }
            '^' => pattern.push_str(SEPARATOR),
            c => {
                if "\\.[]{}()+?$".contains(c) {
                    pattern.push('\\');
                }
                pattern.push(c);
            }
        }
        wildcard = character == '*';
    }
    let end = if anchored_end { "$" } else { "" };
    if domain_only {
        // WebKit supplies a canonical URL with a path boundary.
        return Some(vec![format!(
            "{}{}",
            pattern,
            if exception { "(:[0-9]+)?[/?#]" } else { "[/:]" }
        )]);
    }
    // WebKit has no alternation: another trailing separator matches a
    // boundary character or the end of the URL.
    if trailing_separator {
        Some(vec![format!("{}{}{}", pattern, SEPARATOR, end), format!("{}{}", pattern, end)])
    } else {
        Some(vec![format!("{}{}", pattern, end)])
    }
}

/// A conservative subset: literal escapes, simple character classes and
/// quantifiers, anchors at the ends only - and the regex must not match the
/// empty string.
pub fn supported_regex(regex: &str) -> bool {
    if regex.len() > 512 {
        return false;
    }
    let chars: Vec<char> = regex.chars().collect();
    let mut i = 0;
    if chars.get(i) == Some(&'^') {
        i += 1;
    }
    let mut any = false;
    let mut all_optional = true;
    while i < chars.len() {
        match chars[i] {
            '$' => return i + 1 == chars.len() && any && !all_optional,
            '\\' => {
                i += 1;
                match chars.get(i) {
                    Some(c) if "\\./[]{}()*+?$^-|".contains(*c) => {}
                    _ => return false,
                }
            }
            '[' => {
                i += 1;
                if chars.get(i) == Some(&'^') {
                    i += 1;
                }
                let mut content = 0;
                loop {
                    match chars.get(i) {
                        Some(']') if content > 0 => break,
                        Some(c) if c.is_ascii_alphanumeric() || "_.:/?=&%#@-".contains(*c) => content += 1,
                        _ => return false,
                    }
                    i += 1;
                }
            }
            c if !"[]\\(){}|^$*+?".contains(c) => {}
            _ => return false,
        }
        any = true;
        let optional = matches!(chars.get(i + 1), Some('?') | Some('*'));
        if matches!(chars.get(i + 1), Some('?') | Some('+') | Some('*')) {
            i += 1;
        }
        all_optional &= optional;
        i += 1;
    }
    any && !all_optional
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_plain_domain_block_matches_its_host() {
        let rules = network("||example.com^").unwrap().1;
        assert_eq!(rules.len(), 1);
        assert_eq!(rules[0].trigger.url_filter.as_deref(), Some(r"^[a-z]+://([^/?#]*[.@])?example\.com[/:]"));
        assert_eq!(rules[0].action, Action::Block);
    }

    #[test]
    fn an_exception_keeps_the_exact_host_pattern() {
        let (kind, rules) = network("@@||example.com^").unwrap();
        assert_eq!(kind, Kind::Exception);
        assert!(rules[0].trigger.url_filter.as_deref().unwrap().starts_with(r"^[a-z][a-z0-9+.\-]*://"));
        assert_eq!(rules[0].action, Action::IgnorePreviousRules);
    }

    #[test]
    fn third_party_and_types_land_on_the_trigger() {
        let rules = network("||ads.example^$third-party,script,image").unwrap().1;
        assert_eq!(rules[0].trigger.load_type.as_deref(), Some("third-party"));
        assert_eq!(rules[0].trigger.resource_type, vec!["image", "script"]);
    }

    #[test]
    fn conflicting_load_types_are_refused() {
        assert!(network("||a.b^$third-party,~third-party").is_none());
    }

    #[test]
    fn domain_option_scopes_the_rule() {
        // Includes and excludes can't mix: the whole rule is refused.
        assert!(network("||ads.example^$domain=good.example|~skip.example").is_none());
        let rules = network("||ads.example^$domain=good.example|other.example").unwrap().1;
        assert_eq!(rules[0].trigger.if_domain, vec!["*good.example", "*other.example"]);
        let rules = network("||ads.example^$domain=~skip.example").unwrap().1;
        assert_eq!(rules[0].trigger.unless_domain, vec!["*skip.example"]);
    }

    #[test]
    fn a_document_exception_becomes_a_top_url_rule() {
        let (kind, rules) = network("@@||example.com^$document").unwrap();
        assert_eq!(kind, Kind::Exception);
        assert_eq!(rules[0].trigger.url_filter.as_deref(), Some(".*"));
        assert!(!rules[0].trigger.if_top_url.is_empty());
    }

    #[test]
    fn a_scope_with_other_conditions_is_refused() {
        assert!(network("@@||example.com^$document,third-party").is_none());
        assert!(network("||example.com^$document").is_none()); // not an exception
    }

    #[test]
    fn cosmetic_rules_carry_their_domains() {
        let converted = convert("example.com##.banner");
        assert!(converted.chunks[0].iter().any(|r| matches!(
            &r.action, Action::CssDisplayNone(s) if s == ".banner"
        ) && r.trigger.if_domain == vec!["*example.com"]));
    }

    #[test]
    fn generic_cosmetic_selectors_are_joined() {
        let converted = convert("##.one\n##.two");
        let rules: Vec<&Rule> = converted.chunks.iter().flatten().collect();
        assert_eq!(rules.len(), 1);
        assert_eq!(rules[0].action, Action::CssDisplayNone(".one, .two".into()));
        assert_eq!(converted.count, 1); // one rule begun, two selectors
    }

    #[test]
    fn comments_and_headers_are_skipped_quietly() {
        let converted = convert("! a comment\n[Adblock Plus 2.0]\n");
        assert_eq!(converted.count, 0);
        assert_eq!(converted.skipped, 0);
        assert!(converted.chunks.is_empty());
    }

    #[test]
    fn unsupported_cosmetic_syntax_is_skipped() {
        let converted = convert("example.com#@#.banner");
        assert_eq!(converted.skipped, 1);
        assert!(convert("##:has-text(hi)").skipped == 1);
        assert!(convert("##+js(foo)").skipped == 1);
    }

    #[test]
    fn regex_filters_take_only_the_subset() {
        assert!(network("/ads[0-9]+/").is_some());
        assert!(network("/(?:a|b)/").is_none()); // alternation out
        assert!(network("/a?/").is_none()); // can match empty
        assert!(network("/^abc/").is_some());
    }

    #[test]
    fn the_result_is_chunked() {
        // One exception plus rules: small enough for one chunk.
        let converted = convert("@@||ok.example^\n||ads.example^");
        assert_eq!(converted.chunks.len(), 1);
        assert_eq!(converted.count, 2);
        // Blocks come before exceptions in the chunk.
        assert_eq!(converted.chunks[0].first().unwrap().action, Action::Block);
        assert_eq!(converted.chunks[0].last().unwrap().action, Action::IgnorePreviousRules);
    }
}

//! Port of `Shield.swift` + the parts of `FilterRules.swift` that produce the
//! built-in block list.
//!
//! In the original, the rules are compiled by WebKit into a
//! `WKContentRuleList`. On Windows the equivalent enforcement point is
//! WebView2's `WebResourceRequested` filter for network blocks, and an
//! injected stylesheet for cosmetic hiding. This module keeps the original's
//! data and matching semantics; the enforcement layer comes later.

use std::collections::BTreeSet;

/// Third parties whose only job is to watch or to sell (Shield.unwanted).
pub const UNWANTED: &[&str] = &[
    "doubleclick.net", "googlesyndication.com", "googleadservices.com",
    "googletagservices.com", "google-analytics.com", "googletagmanager.com",
    "adservice.google.com", "amazon-adsystem.com", "adnxs.com", "adsrvr.org",
    "criteo.com", "criteo.net", "taboola.com", "outbrain.com",
    "rubiconproject.com", "pubmatic.com", "openx.net", "casalemedia.com",
    "smartadserver.com", "sharethrough.com", "indexww.com", "bidswitch.net",
    "33across.com", "teads.tv", "moatads.com", "adroll.com",
    "scorecardresearch.com", "quantserve.com", "chartbeat.com",
    "hotjar.com", "mouseflow.com", "fullstory.com", "clarity.ms",
    "mixpanel.com", "amplitude.com", "segment.com", "segment.io",
    "branch.io", "appsflyer.com", "adjust.com", "analytics.tiktok.com",
    "connect.facebook.net", "ads-twitter.com", "analytics.twitter.com",
    "intergient.com", "btloader.com", "ad-delivery.net", "mentorsticks.com",
    "dns-finder.com", "confiant-integrations.net", "cloudflareinsights.com",
    "smartclip.net", "imrworldwide.com",
];

/// The few slots that are reliably an advertisement and nothing else
/// (Shield.slots).
pub const SLOTS: &[&str] = &[
    ".adsbygoogle", "ins.adsbygoogle", "[id^=\"google_ads_\"]",
    "[id^=\"div-gpt-ad\"]", "[id^=\"taboola-\"]", "#taboola-below-article",
    "iframe[src*=\"doubleclick.net\"]", "iframe[src*=\"googlesyndication\"]",
    "iframe[src*=\"amazon-adsystem\"]",
    ".ad-slot", ".ad-slot-container", ".top-banner-ad-container",
    ".ad-leaderboard", ".ad-billboard", ".ad-giga", ".ad-mpu", ".ad-mrec",
    ".ad-unit", ".adunit", ".adslot", ".dfp-ad", ".gpt-ad", ".w_ad",
];

/// Slots hidden only on the sites that use them (Shield.slotsBySite).
pub const SLOTS_BY_SITE: &[(&[&str], &str)] = &[
    (&["*as.com", "*elpais.com"], ".ad"),
    (&["*theguardian.com"], ".top-fronts-banner-ad-container"),
    (&["*independent.co.uk", "*the-independent.com"], "#billboard-wrapper"),
    (&["*cnn.com"], ".ad-slot-header__wrapper"),
    (&["*albumoftheyear.org"], ".headerAd, .homePageAdSquare"),
];

/// Reddit's own promoted posts (Shield.reddit), hidden on reddit.com only.
pub const REDDIT: &[&str] = &[
    "shreddit-ad-post", "shreddit-comments-page-ad", "shreddit-sidebar-ad",
    "shreddit-dynamic-ad-link", "comment-tree-ad", ".promotedlink",
];

pub const REDDIT_SITES: &[&str] = &["*reddit.com"];

/// The WebKit-style URL regex for a blocked domain (Shield.networkFilter).
pub fn network_filter(domain: &str) -> String {
    let escaped = domain.replace('.', "\\.");
    format!(r"^https?://([^/]+\.)?{}[:/]", escaped)
}

/// A generated rule, kept as data so any enforcement layer can consume it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rule {
    pub url_filter: String,
    pub block: bool,
    pub css_display_none: Option<String>,
    pub if_domain: Vec<String>,
    pub third_party_only: bool,
}

impl Rule {
    fn block(domain: &str) -> Self {
        Rule {
            url_filter: network_filter(domain),
            block: true,
            css_display_none: None,
            if_domain: Vec::new(),
            third_party_only: true,
        }
    }

    fn cosmetic(selector: &str) -> Self {
        Rule {
            url_filter: ".*".into(),
            block: false,
            css_display_none: Some(selector.into()),
            if_domain: Vec::new(),
            third_party_only: false,
        }
    }

    fn cosmetic_on(selector: &str, domains: &[&str]) -> Self {
        Rule {
            if_domain: domains.iter().map(|d| d.to_string()).collect(),
            ..Rule::cosmetic(selector)
        }
    }
}

/// Port of `Shield.matches`: a paused site matches its subdomains, but a
/// single-label site ("localhost") matches exactly, never as a suffix.
pub fn site_matches(site: &str, host: &str) -> bool {
    let host = host.to_lowercase();
    let host = host.trim_matches('.');
    if host == site {
        return true;
    }
    site.contains('.') && host.ends_with(&format!(".{}", site))
}

#[derive(Debug, Clone, Default)]
pub struct Shield {
    pub enabled: bool,
    pub paused: BTreeSet<String>,
}

impl Shield {
    pub fn new() -> Self {
        Shield { enabled: true, paused: BTreeSet::new() }
    }

    pub fn is_paused(&self, host: Option<&str>) -> bool {
        match host {
            Some(h) => self.paused.iter().any(|s| site_matches(s, h)),
            None => false,
        }
    }

    pub fn pause(&mut self, host: &str, off: bool) {
        if off {
            self.paused.insert(host.to_string());
        } else {
            self.paused.remove(host);
        }
    }

    pub fn resume_blocking(&mut self, host: &str) {
        self.paused.retain(|s| !site_matches(s, host));
    }

    /// True when blocking is active for this host.
    pub fn active_for(&self, host: Option<&str>) -> bool {
        self.enabled && !self.is_paused(host)
    }

    /// The built-in rule set (Shield.compile), as data.
    pub fn rules(&self) -> Vec<Rule> {
        let mut rules: Vec<Rule> = UNWANTED.iter().map(|d| Rule::block(d)).collect();
        rules.push(Rule::cosmetic(&SLOTS.join(", ")));
        for (sites, selector) in SLOTS_BY_SITE {
            rules.push(Rule::cosmetic_on(selector, sites));
        }
        rules.push(Rule::cosmetic_on(&REDDIT.join(", "), REDDIT_SITES));
        rules
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn filter_escapes_dots() {
        assert_eq!(network_filter("doubleclick.net"), r"^https?://([^/]+\.)?doubleclick\.net[:/]");
    }

    #[test]
    fn paused_site_matches_subdomains() {
        assert!(site_matches("as.com", "as.com"));
        assert!(site_matches("as.com", "www.as.com"));
        assert!(site_matches("as.com", "a.b.as.com"));
        assert!(!site_matches("as.com", "notas.com"));
    }

    #[test]
    fn single_label_site_matches_exactly() {
        assert!(site_matches("localhost", "localhost"));
        assert!(!site_matches("localhost", "app.localhost"));
    }

    #[test]
    fn host_is_trimmed_and_case_insensitive() {
        assert!(site_matches("as.com", "WWW.AS.COM."));
    }

    #[test]
    fn rules_include_domain_blocks_and_cosmetics() {
        let rules = Shield::new().rules();
        assert!(rules.iter().any(|r| r.block && r.url_filter.contains("doubleclick")));
        assert!(rules.iter().any(|r| r.css_display_none.as_deref().unwrap_or("").contains(".adsbygoogle")));
        assert!(rules.iter().any(|r| !r.if_domain.is_empty()));
    }
}

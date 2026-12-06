//! Port of `SoundCloudAds.swift`: SoundCloud's ads, which the third-party
//! list never reached. Rules only; the enforcement layer comes later.

use crate::shield::network_filter;

/// The audio ads endpoint, and nothing else of the API.
pub const AUDIO_ADS: &str = r"^https?://api-v2\.soundcloud\.com(:[0-9]+)?/audio-ads";

/// The banner boxes SoundCloud draws around an ad slot.
pub const BOXES: &[&str] = &[".bannerAd"];

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Rule {
    Block { url_filter: String, if_domain: Vec<String> },
    Hide { selector: String, if_domain: Vec<String> },
}

pub fn sites() -> Vec<String> {
    vec!["*soundcloud.com".to_string()]
}

pub fn rules(sites: &[String]) -> Vec<Rule> {
    vec![
        Rule::Block { url_filter: AUDIO_ADS.to_string(), if_domain: Vec::new() },
        Rule::Block { url_filter: network_filter("adswizz.com"), if_domain: sites.to_vec() },
        Rule::Block { url_filter: network_filter("htlbid.com"), if_domain: sites.to_vec() },
        Rule::Hide { selector: BOXES.join(", "), if_domain: sites.to_vec() },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_audio_ads_endpoint_is_blocked_without_a_site_limit() {
        let rules = rules(&sites());
        assert_eq!(rules[0], Rule::Block { url_filter: AUDIO_ADS.to_string(), if_domain: Vec::new() });
    }

    #[test]
    fn the_ad_scripts_are_blocked_on_soundcloud_only() {
        let rules = rules(&sites());
        for rule in &rules[1..] {
            match rule {
                Rule::Block { url_filter, if_domain } | Rule::Hide { selector: url_filter, if_domain } => {
                    assert_eq!(if_domain, &["*soundcloud.com".to_string()], "{:?}", url_filter);
                }
            }
        }
        assert!(rules.iter().any(|r| matches!(r, Rule::Hide { selector, .. } if selector == ".bannerAd")));
    }

    #[test]
    fn adswizz_is_scoped_so_other_podcast_players_keep_working() {
        let rules = rules(&sites());
        let adswizz = rules.iter().find(|r| matches!(r, Rule::Block { url_filter, .. } if url_filter.contains("adswizz"))).unwrap();
        assert!(matches!(adswizz, Rule::Block { if_domain, .. } if !if_domain.is_empty()));
    }
}

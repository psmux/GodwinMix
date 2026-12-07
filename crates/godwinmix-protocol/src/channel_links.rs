//! Links a channel's viewers can click: a label and an address, shown as a
//! button below or over the player on the channel's watch page.
//!
//! The operator adds them with `channel.link.*`; the watch page reads the
//! ones switched on from `/watch/links/<channel>` and keeps reading, so a
//! link switched on or off shows or goes for everyone watching within a few
//! seconds. Only `http` and `https` addresses are kept.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// The most links one channel keeps.
pub const MAX_LINKS: usize = 12;
/// The longest label, in characters.
pub const MAX_LABEL: usize = 60;
/// The longest address, in bytes.
pub const MAX_URL: usize = 2048;

/// Where on the watch page a link's button sits.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum LinkPlace {
    /// In a row under the player.
    #[default]
    Below,
    /// Over the bottom of the picture.
    Over,
}

/// One link on a channel.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct ChannelLink {
    /// A slug made from the label, unique on its channel.
    pub id: String,
    /// What the button says: `Give online`, `Order of service`.
    pub label: String,
    /// Where it goes. Always `http://` or `https://`.
    pub url: String,
    /// Whether viewers see it now.
    pub shown: bool,
    #[serde(default)]
    pub place: LinkPlace,
}

/// `channel.link.add`.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct ChannelLinkAddRequest {
    /// The channel.
    pub id: String,
    pub label: String,
    /// An `http://` or `https://` address.
    pub url: String,
    /// Shown to viewers straight away. True when left out.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shown: Option<bool>,
    /// `below` the player (the default) or `over` it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub place: Option<LinkPlace>,
}

/// `channel.link.set`: only what is named moves.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct ChannelLinkSetRequest {
    /// The channel.
    pub id: String,
    /// The link's id, from `channel.link.list`.
    pub link: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    /// Show it to viewers, or hide it, without forgetting it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shown: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub place: Option<LinkPlace>,
}

/// `channel.link.remove`.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct ChannelLinkRemoveRequest {
    /// The channel.
    pub id: String,
    /// The link's id.
    pub link: String,
}

/// What `channel.link.*` answers: the channel's links, in the order a viewer
/// sees them.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct ChannelLinks {
    pub channel: String,
    pub links: Vec<ChannelLink>,
}

/// Why an address cannot be a viewer link, or `None` when it can.
pub fn url_problem(url: &str) -> Option<&'static str> {
    let lower = url.to_ascii_lowercase();
    let rest = lower.strip_prefix("https://").or_else(|| lower.strip_prefix("http://"));
    match rest {
        _ if url.len() > MAX_URL => Some("is longer than 2048 bytes"),
        _ if url.chars().any(|c| c.is_control() || c.is_whitespace()) => Some("has a space or a control character in it"),
        None => Some("does not start with http:// or https://"),
        Some(r) if r.is_empty() || r.starts_with('/') => Some("names no host"),
        Some(_) => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_web_addresses_are_links() {
        assert_eq!(url_problem("https://give.example/church"), None);
        assert_eq!(url_problem("HTTP://Example.com"), None);
        assert!(url_problem("javascript:alert(1)").is_some());
        assert!(url_problem("data:text/html,hi").is_some());
        assert!(url_problem("https://").is_some());
        assert!(url_problem("https:///path").is_some());
        assert!(url_problem("https://a.example/ b").is_some());
        assert!(url_problem(&format!("https://a.example/{}", "x".repeat(MAX_URL))).is_some());
    }

    #[test]
    fn a_link_without_a_place_sits_below() {
        let l: ChannelLink = serde_json::from_str(r#"{"id":"give","label":"Give","url":"https://a.example","shown":true}"#).unwrap();
        assert_eq!(l.place, LinkPlace::Below);
    }
}

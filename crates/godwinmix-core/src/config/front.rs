//! The `[ingest]`, `[scenes]` and `[runtime]` tables: how the studio shows
//! where encoders publish, what channels are called, what a fresh studio does
//! with its first input, and whether the media side waits until it is needed.
//!
//! Every key is off or empty by default, so a config without these tables
//! behaves as before.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// `[ingest]`: the addresses encoders are given, when this machine is reached
/// through something else (a proxy, a NAT, a name in DNS), and the names
/// channels are shown with.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct IngestConfig {
    /// The RTMP server part encoders are given, for example
    /// `rtmp://live.example.com`. Each channel adds `/<app>`. Unset means
    /// this machine's own address and port.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub advertise_rtmp: Option<String>,
    /// The RTMPS server part, for example `rtmps://live.example.com:1936`.
    /// Each channel adds `/<app>`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub advertise_rtmps: Option<String>,
    /// The SRT server part, for example `srt://live.example.com:9000`. Each
    /// channel adds `?streamid=<app>/<key>`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub advertise_srt: Option<String>,
    /// `[ingest.channel_names]`: `app = "Display name"`. The channel with
    /// that application name is shown with that name, and so is the input its
    /// stream becomes. A rename with `channel.set` holds until this table
    /// gives the channel another name.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub channel_names: BTreeMap<String, String>,
}

impl IngestConfig {
    pub fn is_default(&self) -> bool {
        self == &Self::default()
    }

    /// The advertised server part for `protocol` (`rtmp`, `rtmps` or `srt`),
    /// without a trailing slash, when one is set and not blank.
    pub fn advertised(&self, protocol: &str) -> Option<&str> {
        let v = match protocol {
            "rtmp" => self.advertise_rtmp.as_deref(),
            "rtmps" => self.advertise_rtmps.as_deref(),
            "srt" => self.advertise_srt.as_deref(),
            _ => None,
        }?;
        let v = v.trim().trim_end_matches('/');
        (!v.is_empty()).then_some(v)
    }
}

/// `[scenes]`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct ScenesConfig {
    /// Put the first live input into the first scene when that scene is
    /// empty and no input has been placed anywhere yet, so a fresh studio
    /// shows the first encoder that connects without anyone placing it.
    #[serde(default)]
    pub auto_add_first_input: bool,
}

impl ScenesConfig {
    pub fn is_default(&self) -> bool {
        self == &Self::default()
    }
}

/// `[runtime]`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct RuntimeConfig {
    /// Start with no media running: no programme pipeline, encoders, preview
    /// renderers or encoder calibration until an input starts receiving or a
    /// studio client connects, and take them down again once the last input
    /// and client have been gone for `lazy_media_linger_seconds`. For a mixer
    /// that sits idle most of the time on a small machine.
    #[serde(default)]
    pub lazy_media: bool,
    /// How long the media side stays up after the last input and client are
    /// gone, when `lazy_media` is on.
    #[serde(default = "default_linger")]
    pub lazy_media_linger_seconds: u64,
}

fn default_linger() -> u64 {
    60
}

impl Default for RuntimeConfig {
    fn default() -> Self {
        RuntimeConfig { lazy_media: false, lazy_media_linger_seconds: default_linger() }
    }
}

impl RuntimeConfig {
    pub fn is_default(&self) -> bool {
        self == &Self::default()
    }
}

#[cfg(test)]
mod tests {
    use super::super::Config;

    #[test]
    fn the_tables_read_from_toml_and_are_off_when_absent() {
        let empty: Config = toml::from_str("").unwrap();
        assert!(empty.ingest.is_default() && empty.scenes.is_default() && empty.runtime.is_default());
        assert_eq!(empty.runtime.lazy_media_linger_seconds, 60);
        assert_eq!(empty.ui.show_ingest_ports, None);
        let cfg: Config = toml::from_str(
            r#"
[ingest]
advertise_rtmp = "rtmp://live.example.com/"
advertise_rtmps = "rtmps://live.example.com:1936"
advertise_srt = " "
[ingest.channel_names]
live = "Sunday service"
[ui]
show_ingest_ports = false
[scenes]
auto_add_first_input = true
[runtime]
lazy_media = true
lazy_media_linger_seconds = 5
"#,
        )
        .unwrap();
        assert_eq!(cfg.ingest.advertised("rtmp"), Some("rtmp://live.example.com"));
        assert_eq!(cfg.ingest.advertised("rtmps"), Some("rtmps://live.example.com:1936"));
        assert_eq!(cfg.ingest.advertised("srt"), None, "a blank value is unset");
        assert_eq!(cfg.ingest.channel_names["live"], "Sunday service");
        assert_eq!(cfg.ui.show_ingest_ports, Some(false));
        assert!(cfg.scenes.auto_add_first_input);
        assert!(cfg.runtime.lazy_media);
        assert_eq!(cfg.runtime.lazy_media_linger_seconds, 5);
        assert!(!cfg.extra.contains_key("ingest") && !cfg.extra.contains_key("runtime"));
    }
}

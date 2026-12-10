//! Where channels live on disk.
//!
//! `<stem>.channels.toml` beside the runtime store, the way the scene
//! collection sits beside it as `<stem>.scenes.json`. Beside rather than
//! inside, because the runtime store is rewritten whole by the mixer thread
//! every time a source changes, and two writers on one file is how a change
//! gets lost. Keys are not in it: only their ids, labels and hints. The keys
//! themselves are sealed in the secret store, the same one plugin secrets use.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use godwinmix_protocol::channel_ingest::{rtmp_only, CertificateInfo, ChannelProtocol, Rtmps};
use godwinmix_protocol::channels::KeyMode;
use godwinmix_protocol::rendition::RenditionChoice;
use serde::{Deserialize, Serialize};

/// One channel, as it is kept.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Record {
    pub id: String,
    pub name: String,
    pub app: String,
    #[serde(default = "yes")]
    pub enabled: bool,
    #[serde(default = "yes")]
    pub auto_source: bool,
    #[serde(default)]
    pub key_mode: KeyMode,
    /// A channel written before protocols existed took RTMP alone.
    #[serde(default = "rtmp_only")]
    pub protocols: Vec<ChannelProtocol>,
    #[serde(default, skip_serializing_if = "is_off")]
    pub rtmps: Rtmps,
    #[serde(default)]
    pub keys: Vec<KeyRecord>,
    /// Sources this channel added, so a restart knows which are its own to
    /// take away again.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub auto_sources: Vec<String>,
    /// The backup rule each of those sources had when its encoder stopped
    /// and the source went, given back to it when the encoder returns.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub auto_rules: BTreeMap<String, godwinmix_protocol::backup::OnLoss>,
    /// Where its streams are sent on to. The address and key of each are
    /// sealed in the secret store; only what a list shows is here.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub destinations: Vec<DestinationRecord>,
    /// What feeds it. Left out for an encoder, as before feeds existed.
    #[serde(default, skip_serializing_if = "super::feed::StoredFeed::is_encoder")]
    pub feed: super::feed::StoredFeed,
    /// Links its viewers can click on its watch page.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub links: Vec<godwinmix_protocol::channel_links::ChannelLink>,
    /// The name `[ingest.channel_names]` last gave this channel. The config's
    /// name is applied when it differs from this, so a rename with
    /// `channel.set` holds until the config names the channel anew.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub config_name: Option<String>,
    /// Anything another part of the core keeps on a channel, such as its
    /// destinations, carried through untouched.
    #[serde(default, flatten)]
    pub extra: BTreeMap<String, toml::Value>,
}

fn yes() -> bool {
    true
}

fn is_off(rtmps: &Rtmps) -> bool {
    *rtmps == Rtmps::default()
}

/// A key without its secret.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct KeyRecord {
    pub id: String,
    pub label: String,
    pub created: String,
    pub hint: String,
    /// A person typed the secret rather than the mixer making it.
    #[serde(default, skip_serializing_if = "is_false")]
    pub imported: bool,
}

/// A destination without its address or key.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DestinationRecord {
    pub id: String,
    pub platform: String,
    pub label: String,
    /// Scheme, host and port, for a person reading this file.
    pub uri_host: String,
    #[serde(default)]
    pub has_key: bool,
    pub stream: String,
    pub enabled: bool,
    /// What it asked to be converted to, when it asked.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rendition: Option<RenditionChoice>,
}

#[derive(Debug, Default, Serialize, Deserialize)]
struct File {
    /// The default channel was made once. Kept after it is removed, so a
    /// person who deleted it does not find it back at the next start.
    #[serde(default, skip_serializing_if = "is_false")]
    default_made: bool,
    /// What RTMPS answers with, without the certificate or its key: those
    /// are sealed in the secret store.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    certificate: Option<CertificateInfo>,
    #[serde(default)]
    channels: Vec<Record>,
}

fn is_false(b: &bool) -> bool {
    !*b
}

/// Everything the channels file keeps.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Stored {
    pub channels: Vec<Record>,
    pub certificate: Option<CertificateInfo>,
    /// See `File::default_made`.
    pub default_made: bool,
}

/// The channels file's path, given the runtime store's.
pub fn path_beside(runtime_store: &Path) -> PathBuf {
    let stem = runtime_store.file_stem().map(|s| s.to_string_lossy().to_string());
    match stem {
        Some(stem) => runtime_store.with_file_name(format!("{stem}.channels.toml")),
        None => runtime_store.with_extension("channels.toml"),
    }
}

/// Read the channels, or none when there is no file yet. A file that will not
/// parse is an error rather than an empty list: saving over it would lose
/// somebody's channels.
pub fn load(path: &Path) -> Result<Stored> {
    if !path.exists() {
        return Ok(Stored::default());
    }
    let text = std::fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))?;
    let file: File = toml::from_str(&text).with_context(|| format!("reading {}", path.display()))?;
    Ok(Stored { channels: file.channels, certificate: file.certificate, default_made: file.default_made })
}

/// Write them, through a temporary file and a rename.
pub fn save(path: &Path, stored: &Stored) -> Result<()> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).with_context(|| format!("making {}", dir.display()))?;
    }
    let file = File {
        channels: stored.channels.clone(),
        certificate: stored.certificate.clone(),
        default_made: stored.default_made,
    };
    let body = toml::to_string_pretty(&file)
        .context("the channels would not serialise")?;
    let text = format!(
        "# Channels, managed from the GodwinMix UI or API.\n\
         # Keys are sealed in the secret store; only their hints are here.\n\n{body}"
    );
    let temp = path.with_extension("toml.tmp");
    std::fs::write(&temp, text).with_context(|| format!("writing {}", temp.display()))?;
    std::fs::rename(&temp, path).with_context(|| format!("moving the channels into {}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn channels_round_trip_and_keep_what_another_module_wrote() {
        let dir = std::env::temp_dir().join(format!("gmx-channels-{}", std::process::id()));
        let path = path_beside(&dir.join("godwinmix.runtime.toml"));
        assert!(path.ends_with("godwinmix.runtime.channels.toml"));
        let mut record = Record {
            id: "sunday-service".into(),
            name: "Sunday service".into(),
            app: "sunday-service".into(),
            enabled: true,
            auto_source: true,
            key_mode: KeyMode::Query,
            protocols: vec![ChannelProtocol::Rtmp, ChannelProtocol::Srt],
            rtmps: Rtmps { enabled: true, port: 8443 },
            keys: vec![KeyRecord {
                id: "obs".into(),
                label: "OBS".into(),
                created: "2026-09-29T10:00:00Z".into(),
                hint: "x7kq".into(),
                imported: true,
            }],
            auto_sources: vec![],
            auto_rules: Default::default(),
            config_name: None,
            destinations: vec![DestinationRecord {
                id: "youtube".into(),
                platform: "youtube".into(),
                label: "YouTube".into(),
                uri_host: "rtmp://a.rtmp.youtube.com".into(),
                has_key: true,
                stream: "*".into(),
                enabled: true,
                rendition: Some(RenditionChoice::Preset(godwinmix_protocol::rendition::PresetRef { preset: "youtube-720p30".into() })),
            }],
            feed: super::super::feed::StoredFeed::Programme { show: Some("main".into()), key: "programme".into() },
            links: vec![godwinmix_protocol::channel_links::ChannelLink {
                id: "give".into(),
                label: "Give".into(),
                url: "https://give.example/".into(),
                shown: false,
                place: godwinmix_protocol::channel_links::LinkPlace::Over,
            }],
            extra: BTreeMap::new(),
        };
        record.extra.insert("later".into(), toml::Value::Array(vec![]));
        let stored = Stored { channels: vec![record], certificate: None, default_made: true };
        save(&path, &stored).unwrap();
        let text = std::fs::read_to_string(&path).unwrap();
        assert!(!text.contains("secret ="), "a key's secret is never written here: {text}");
        assert_eq!(load(&path).unwrap(), stored);
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn no_file_is_no_channels_and_a_broken_one_is_an_error() {
        let dir = std::env::temp_dir().join(format!("gmx-channels-bad-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("x.channels.toml");
        assert!(load(&path).unwrap().channels.is_empty());
        std::fs::write(&path, "[[channels]]\nid = \"old\"\nname = \"Old\"\napp = \"old\"\n").unwrap();
        let old = load(&path).unwrap();
        assert_eq!(old.channels[0].protocols, vec![ChannelProtocol::Rtmp], "a channel from before protocols is RTMP");
        assert!(!old.channels[0].rtmps.enabled);
        assert!(old.channels[0].feed.is_encoder(), "a channel from before feeds is fed by an encoder");
        std::fs::write(&path, "channels = 7").unwrap();
        assert!(load(&path).is_err());
        std::fs::remove_dir_all(&dir).ok();
    }
}

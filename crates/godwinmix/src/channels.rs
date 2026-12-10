//! Channels: the core's half.
//!
//! A channel is a named place encoders publish to, over RTMP, RTMPS, SRT or
//! WHIP with one set of keys (`dev/plans/channels-contract.md`,
//! `dev/plans/shows-and-renditions.md`). The listeners are the ingest
//! plugin's `ingest/discover`, which opens each port only while a channel
//! uses it; WHIP arrives on the control port and is handed to it
//! (`crate::control::whip`). This module owns everything else. It keeps the
//! channels and their keys, persists them beside the runtime store, seals the
//! keys and the RTMPS certificate in the secret store, hands the listener its
//! table, hears back what goes live, and turns a live stream into a mixer
//! source when the channel says to.
//!
//! ```text
//!   channel.* methods ──► Channels ──set_extra + configure──► ingest/discover
//!                            ▲                                   │
//!                            └──── event/channel.* ◄── pump ◄────┘
//!                            │
//!                            ├──► mixer: AddSource / RemoveSource (auto_source)
//!                            └──► event/channel.changed, .removed, .refused
//! ```
//!
//! Every call here may block (a file write, a plugin call of up to five
//! seconds), so the method handlers run it on the blocking pool, and the
//! plugin's events are handled on a thread of this module's own. Nothing here
//! touches a pipeline except through the mixer's command queue.

mod auto;
mod default;
mod destinations;
mod edit;
mod events;
pub mod feed;
pub mod feed_loop;
mod guard;
mod handover;
pub mod hooks;
pub(crate) mod keys;
mod kept_rules;
mod links;
mod live;
mod names;
mod tracks;
mod newkey;
pub mod local;
pub(crate) mod net;
mod ports;
pub mod project;
mod reveal;
mod sending;
mod store;
pub mod target;
mod thumb;
mod tls;
pub(crate) mod transcode;
mod view;
mod whip;

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU16, Ordering};
use std::sync::{Arc, OnceLock, Weak};

use godwinmix_core::mixer::MixerHandle;
use godwinmix_core::plugin::supervisor::Supervisor;
use godwinmix_core::secrets::Secrets;
use godwinmix_protocol::channels::{CertificateInfo, Channel, ChannelList, RtmpInfo};
use godwinmix_protocol::error::RpcError;
use godwinmix_protocol::types::Event;
use guard::Lock;
use parking_lot::Mutex;
use serde_json::Value;
use tracing::error;

pub use live::Live;
pub use local::{WatchLinks, WatchWant};
pub use ports::Ports;
pub use whip::Whip;
pub use store::Record;
pub use thumb::jpeg as thumbnail_jpeg;

/// The plugin that holds the listener.
pub const PLUGIN: &str = "ingest";
/// Its provide, for a tool call to it by name.
pub const PROVIDE: &str = "ingest/discover";

/// Every channel, and what is live on each.
pub struct Channels {
    /// `None` for a core with no config file, and for one whose channels
    /// file would not parse: then nothing is written over it.
    store: Option<PathBuf>,
    records: Lock<Vec<Record>>,
    /// What RTMPS answers with; the certificate and key are sealed.
    certificate: Lock<Option<CertificateInfo>>,
    /// What the listener last said about its ports.
    listeners: Lock<Vec<Value>>,
    /// The ports from the settings, for addresses of listeners not open yet.
    ports: Ports,
    live: Lock<Vec<Live>>,
    /// What the listener last said about each destination.
    sending: Lock<Vec<sending::Sending>>,
    /// What each feed last said. See `feed.rs`.
    feeds: Lock<Vec<feed::Seen>>,
    /// The task that keeps the programme's outputs in step. See `feed_loop.rs`.
    feed_loop: OnceLock<Arc<feed_loop::Loop>>,
    /// Destination edits, one at a time, so two cannot seal over each other.
    edits: Mutex<()>,
    port: AtomicU16,
    /// Destinations that asked for a rendition: their plans and tickets.
    transcode: transcode::Transcode,
    /// The table the listener was last handed, so a replan that changes
    /// nothing does not call it.
    handed: Lock<Option<Value>>,
    /// The renditions' watch thread is running.
    watching: AtomicBool,
    /// The default channel was made once, or never will be: this mixer had
    /// channels of its own before it existed. See `default.rs`.
    default_made: AtomicBool,
    /// Where `channel.stream.state` and `channel.destination.state` go; unset
    /// until the owner of the hooks hands them over. See `hooks.rs`.
    hooks: OnceLock<Arc<dyn hooks::Hook>>,
    /// Itself, for the watch thread.
    me: OnceLock<Weak<Channels>>,
    plugins: Arc<Supervisor>,
    /// Where events go: this core's clients, or the station's.
    mixer: MixerHandle,
    /// Where a live stream becomes a source. See `target.rs`.
    target: Arc<dyn target::Programme>,
    secrets: &'static Secrets,
    /// The station's watch links, under a station. See `local.rs`.
    watch: OnceLock<Arc<dyn local::WatchLinks>>,
}

impl Channels {
    /// Read the channels, hand the listener its table before it starts, and
    /// start listening for what it says.
    pub fn open(
        runtime_store: Option<PathBuf>,
        ports: Ports,
        plugins: Arc<Supervisor>,
        mixer: MixerHandle,
        target: Arc<dyn target::Programme>,
        secrets: &'static Secrets,
    ) -> Arc<Channels> {
        let data_dir = runtime_store.as_deref().and_then(|p| p.parent()).map(|p| p.to_path_buf());
        let path = runtime_store.map(|p| store::path_beside(&p));
        let (stored, store) = match path.as_deref().map(store::load) {
            None => (store::Stored::default(), None),
            Some(Ok(stored)) => (stored, path),
            Some(Err(e)) => {
                error!(error = %format!("{e:#}"), "the channels file would not parse; no channel is served and nothing is written over it");
                mixer.publish_alert(
                    godwinmix_core::state::Severity::Error,
                    format!("the channels file would not parse, so no channel is served: {e:#}. Fix or move it, then restart."),
                );
                (store::Stored::default(), None)
            }
        };
        // A mixer that already had channels when the default arrived is past
        // needing one.
        let made = stored.default_made || !stored.channels.is_empty();
        let channels = Arc::new(Channels {
            store,
            records: Lock::new("records", stored.channels),
            certificate: Lock::new("certificate", stored.certificate),
            listeners: Lock::new("listeners", Vec::new()),
            live: Lock::new("live", Vec::new()),
            sending: Lock::new("sending", Vec::new()),
            feeds: Lock::new("feeds", Vec::new()),
            feed_loop: OnceLock::new(),
            edits: Mutex::new(()),
            port: AtomicU16::new(ports.rtmp),
            transcode: transcode::Transcode::new(data_dir),
            handed: Lock::new("handed", None),
            watching: AtomicBool::new(false),
            default_made: AtomicBool::new(made),
            hooks: OnceLock::new(),
            me: OnceLock::new(),
            ports,
            plugins,
            mixer,
            target,
            secrets,
            watch: OnceLock::new(),
        });
        let _ = channels.me.set(Arc::downgrade(&channels));
        // A show under a station has no channels of its own: it neither makes
        // the default one nor talks to a listener, which is the station's.
        if crate::station::show::under_station() {
            return channels;
        }
        channels.make_default(godwinmix_core::plugin::loader::get(PLUGIN).is_some());
        channels.apply_config_names();
        channels.hand_over(false);
        events::start(&channels);
        channels
    }

    /// The mixer, for a call that waits on its queue. Never under a lock.
    fn target(&self) -> &dyn target::Programme {
        guard::assert_free("the mixer");
        &*self.target
    }

    /// The listener plugin, for a call that waits up to five seconds on it.
    /// Never under a lock.
    fn plugins(&self) -> &Supervisor {
        guard::assert_free("the listener plugin");
        &self.plugins
    }

    /// Persist, hand the listener the new table, and say what changed.
    fn commit(&self, changed: Option<&str>) -> Result<(), RpcError> {
        self.persist().map_err(|e| RpcError::internal(format!("saving the channels: {e:#}")))?;
        self.hand_over(true);
        self.poke_feeds();
        if let Some(id) = changed {
            self.announce(id);
        }
        Ok(())
    }

    fn persist(&self) -> anyhow::Result<()> {
        let Some(path) = &self.store else { return Ok(()) };
        let stored = store::Stored {
            channels: self.records.lock().clone(),
            certificate: self.certificate.lock().clone(),
            default_made: self.default_made.load(Ordering::Relaxed),
        };
        store::save(path, &stored)
    }

    /// `event/channel.changed` for one channel.
    fn announce(&self, id: &str) {
        self.watch_moved();
        if let Some(channel) = self.channel(id) {
            self.mixer.emit(Event::ChannelChanged { channel: Box::new(channel) });
        }
    }

    /// `channel.list`.
    pub fn list(&self) -> ChannelList {
        self.refresh();
        let records = self.records.lock().clone();
        ChannelList {
            channels: records.iter().map(|r| self.view(r)).collect(),
            rtmp: self.rtmp(),
            listeners: self.listener_rows(),
            hosts: self.hosts(),
            certificate: self.certificate.lock().clone(),
            advertise: ["rtmp", "rtmps", "srt"]
                .into_iter()
                .filter_map(|p| self.ports.ingest.advertised(p).map(|a| (p.to_string(), a.to_string())))
                .collect(),
            show_ports: self.ports.show_ports,
        }
    }

    /// Where encoders reach this mixer: the hosts of the advertised addresses
    /// when the config sets any, else this machine's own addresses.
    fn hosts(&self) -> Vec<String> {
        let mut out: Vec<String> = Vec::new();
        for p in ["rtmp", "rtmps", "srt"] {
            if let Some(host) = self.ports.ingest.advertised(p).and_then(advertised_host) {
                if !out.contains(&host) {
                    out.push(host);
                }
            }
        }
        if out.is_empty() {
            net::hosts()
        } else {
            out
        }
    }

    /// Whether any channel stream is live now.
    pub fn receiving(&self) -> bool {
        self.live.lock().iter().any(|l| l.state == "live")
    }

    /// What the live streams bring in, as last counted, in kbit/s.
    pub fn ingress_kbps(&self) -> u32 {
        let live = self.live.lock();
        live.iter().filter(|l| l.state == "live").map(|l| l.video.as_ref().map_or(0, |v| v.kbps) + l.audio.as_ref().map_or(0, |a| a.kbps)).sum()
    }

    /// `channel.get`.
    pub fn get(&self, id: &str) -> Result<Channel, RpcError> {
        self.refresh();
        self.channel(id).ok_or_else(|| self.not_found(id))
    }

    fn not_found(&self, id: &str) -> RpcError {
        let ids: Vec<String> = self.records.lock().iter().map(|r| r.id.clone()).collect();
        RpcError::not_found("channel", id, &ids)
    }

    /// The RTMP port, and whether it is open.
    fn rtmp(&self) -> RtmpInfo {
        let port = self.port.load(Ordering::Relaxed);
        let running = self.plugins().is_running(PLUGIN);
        let listening = running && self.rtmp_open();
        // Closed because no channel has RTMP on is not a problem; closed
        // because the plugin is not there, or the port would not bind, is.
        let problem = if running {
            self.listener_rows().into_iter().find(|r| r.protocol == "rtmp").and_then(|r| r.problem)
        } else {
            Some(net::why_not_listening(PLUGIN))
        };
        let urls = match self.ports.ingest.advertised("rtmp") {
            Some(a) => vec![a.to_string()],
            None => net::urls(port),
        };
        RtmpInfo { port, urls, listening, problem }
    }
}

/// The host in `scheme://host[:port][/..]`.
fn advertised_host(url: &str) -> Option<String> {
    let rest = url.split_once("://").map_or(url, |(_, r)| r);
    let authority = rest.split(['/', '?']).next()?;
    let host = if let Some(v6) = authority.strip_prefix('[') {
        v6.split(']').next()?
    } else {
        authority.rsplit_once(':').map_or(authority, |(h, _)| h)
    };
    (!host.is_empty()).then(|| host.to_string())
}

#[cfg(test)]
mod advertised_tests {
    use super::advertised_host;

    #[test]
    fn the_host_of_an_advertised_address() {
        assert_eq!(advertised_host("rtmp://live.example.com").as_deref(), Some("live.example.com"));
        assert_eq!(advertised_host("rtmps://live.example.com:1936").as_deref(), Some("live.example.com"));
        assert_eq!(advertised_host("srt://192.0.2.7:9000").as_deref(), Some("192.0.2.7"));
        assert_eq!(advertised_host("rtmp://[2001:db8::1]:1935/x").as_deref(), Some("2001:db8::1"));
        assert_eq!(advertised_host("rtmp://"), None);
    }
}

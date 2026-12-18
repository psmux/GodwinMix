//! The ways a channel's watch link is offered to viewers: the fast mode,
//! WebRTC, LL-HLS and HLS. The operator picks them on the link's address,
//! beside its other params (`hls://?ways=webrtc,llhls,hls&part_ms=200`);
//! with no `ways` every way this build carries is offered.
//!
//! LL-HLS needs parts in the playlist, so a link that offers it and names
//! no part length gets [`HlsParams::PART_MS`]. HLS is always offered: it is
//! what every other way falls back to.

use super::spec::{self, HlsSpec};
use crate::station::state::Station;
use godwinmix_core::hls::HlsParams;
use serde_json::{json, Value};

pub const FAST: &str = "fast";
pub const WEBRTC: &str = "webrtc";
pub const LLHLS: &str = "llhls";
pub const HLS: &str = "hls";
/// Fastest first, the order the watch page tries them in on Auto.
pub const ALL: [&str; 4] = [FAST, WEBRTC, LLHLS, HLS];

/// The ways an address offers, in [`ALL`]'s order.
pub fn parse(server: &str) -> Vec<&'static str> {
    let query = server.split_once('?').map(|(_, q)| q).unwrap_or_default();
    let Some(list) = query.split('&').find_map(|kv| kv.strip_prefix("ways=")) else { return ALL.to_vec() };
    let named: Vec<String> = list.split([',', '+', ' ']).map(|w| w.trim().to_ascii_lowercase().replace(['-', '_'], "")).collect();
    let mut out: Vec<&'static str> = ALL.iter().copied().filter(|w| named.iter().any(|n| n == w)).collect();
    if !out.contains(&HLS) {
        out.push(HLS);
    }
    out
}

/// Words in `ways=` that are not a way, for the refusal that names them.
pub fn unknown(server: &str) -> Vec<String> {
    let query = server.split_once('?').map(|(_, q)| q).unwrap_or_default();
    let Some(list) = query.split('&').find_map(|kv| kv.strip_prefix("ways=")) else { return Vec::new() };
    list.split([',', '+', ' '])
        .map(|w| w.trim().to_ascii_lowercase().replace(['-', '_'], ""))
        .filter(|w| !w.is_empty() && !ALL.contains(&w.as_str()))
        .collect()
}

/// The link's HLS params, with parts on when it offers LL-HLS.
pub fn spec(server: &str) -> HlsSpec {
    let mut s = spec::read(server);
    if parse(server).contains(&LLHLS) && s.params.part_ms == 0 {
        s.params.part_ms = HlsParams::PART_MS.min(s.params.segment_ms / 2);
    }
    s
}

/// What the watch page is told: the ways it may use and the numbers it
/// tunes them by. `rtc` is whether this build has WebRTC at all.
pub fn answer(server: &str, rtc: bool) -> Value {
    let s = spec(server);
    let ways: Vec<&str> = parse(server).into_iter().filter(|w| rtc || !matches!(*w, FAST | WEBRTC)).collect();
    json!({
        "ways": ways,
        "segment_ms": s.params.segment_ms,
        "part_ms": s.params.part_ms,
    })
}

/// What a channel's destination view says of a watch link's ways.
pub fn view(server: &str) -> godwinmix_protocol::destination::WatchWays {
    let s = spec(server);
    godwinmix_protocol::destination::WatchWays {
        ways: parse(server).into_iter().map(str::to_string).collect(),
        segment_ms: s.params.segment_ms,
        part_ms: s.params.part_ms,
    }
}

/// The address of a channel's watch link, if it has that link switched on.
pub fn server_of(st: &Station, channel: &str, destination: &str) -> Option<String> {
    let channels = st.channels.get()?;
    channels.watch_wants().into_iter().find(|w| w.channel == channel && w.destination == destination).map(|w| w.server)
}

/// The ways a link offers on this build, empty when there is no such link.
pub fn offered_here(st: &Station, channel: &str, destination: &str) -> Vec<&'static str> {
    let Some(server) = server_of(st, channel, destination) else { return Vec::new() };
    let rtc = godwinmix_core::preview::whep::available();
    parse(&server).into_iter().filter(|w| rtc || !matches!(*w, FAST | WEBRTC)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_way_is_offered_unless_the_operator_names_some() {
        assert_eq!(parse("hls://"), ALL.to_vec());
        assert_eq!(parse("hls://?segment_ms=1000"), ALL.to_vec());
        assert_eq!(parse("hls://?ways=webrtc,hls"), vec![WEBRTC, HLS]);
        assert_eq!(parse("hls://?ways=LL-HLS+Fast"), vec![FAST, LLHLS, HLS], "case, dashes and plus signs are forgiven; HLS stays");
        assert_eq!(unknown("hls://?ways=fast,quic,hls"), vec!["quic".to_string()]);
        assert!(unknown("hls://?ways=fast").is_empty());
    }

    #[test]
    fn a_link_offering_ll_hls_gets_parts_and_keeps_a_part_length_it_was_given() {
        assert_eq!(spec("hls://").params.part_ms, HlsParams::PART_MS);
        assert_eq!(spec("hls://?segment_ms=1000").params.part_ms, 333);
        assert_eq!(spec("hls://?segment_ms=1000&part_ms=100").params.part_ms, 100);
        assert_eq!(spec("hls://?ways=webrtc,hls").params.part_ms, 0, "no LL-HLS, no parts");
        assert_eq!(spec("hls://?segment_ms=500").params.part_ms, 250, "half a segment at most");
    }

    #[test]
    fn the_page_is_told_the_ways_and_the_numbers_and_nothing_this_build_lacks() {
        let a = answer("hls://?segment_ms=1000&part_ms=200", true);
        assert_eq!(a["ways"], json!(["fast", "webrtc", "llhls", "hls"]));
        assert_eq!(a["segment_ms"], 1000);
        assert_eq!(a["part_ms"], 200);
        assert_eq!(answer("hls://", false)["ways"], json!(["llhls", "hls"]));
    }
}

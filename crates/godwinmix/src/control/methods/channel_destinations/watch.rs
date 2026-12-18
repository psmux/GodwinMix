//! `ways` and `part_ms` on `channel.destination.set`: the ways a watch link
//! offers viewers, written into its `hls://` address beside whatever else
//! the address already says, so a viewer key or a segment length set some
//! other way stays as it was.

use godwinmix_protocol::destination::{Carriage, Platform};
use godwinmix_protocol::error::RpcError;

use crate::station::direct::hls::ways;

/// The shortest and longest LL-HLS part a link may ask for.
pub const PART_RANGE: (u32, u32) = (100, 333);

/// `server` with `ways` and `part_ms` written in, or why not.
pub fn merge(p: &Platform, server: &str, asked: Option<&[String]>, part_ms: Option<u32>) -> Result<String, RpcError> {
    if p.carriage != Carriage::Hls {
        let msg = format!("`ways` and `part_ms` are for a watch link, and this is {}. Leave them out.", p.title);
        return Err(RpcError::invalid_params(msg).with("field", "ways"));
    }
    let mut pairs = query(server);
    if let Some(asked) = asked {
        let named = words(asked)?;
        set(&mut pairs, "ways", (named.len() < ways::ALL.len()).then(|| named.join(",")));
    }
    if let Some(ms) = part_ms {
        if ms != 0 && !(PART_RANGE.0..=PART_RANGE.1).contains(&ms) {
            let msg = format!("A part of {ms} ms is not one a watch link takes. Send 100 to 333, or 0 for no parts.");
            return Err(RpcError::invalid_params(msg).with("field", "part_ms").with("min", PART_RANGE.0).with("max", PART_RANGE.1));
        }
        set(&mut pairs, "part_ms", (ms != 0).then(|| ms.to_string()));
    }
    // Off the address itself: one whose part does not fit reads back as
    // the defaults, which would hide the very thing being checked.
    let segment = pairs
        .iter()
        .find(|(k, _)| k == "segment_ms")
        .and_then(|(_, v)| v.parse().ok())
        .unwrap_or(godwinmix_core::hls::HlsParams::default().segment_ms);
    if let Some(ms) = part_ms.filter(|ms| *ms != 0 && *ms > segment / 2) {
        let msg = format!("A part of {ms} ms is more than half this link's {segment} ms segments. Send {} or less.", segment / 2);
        return Err(RpcError::invalid_params(msg).with("field", "part_ms").with("max", segment / 2));
    }
    Ok(address(&pairs))
}

/// The ways asked, checked, in the order the watch page tries them, with
/// `hls` always among them.
fn words(asked: &[String]) -> Result<Vec<&'static str>, RpcError> {
    let joined = asked.join(",");
    let wrong = ways::unknown(&format!("hls://?ways={joined}"));
    if !wrong.is_empty() {
        let msg = format!("{} is not a way to watch. The ways are fast, webrtc, llhls and hls.", wrong.join(", "));
        return Err(RpcError::invalid_params(msg).with("field", "ways").with("ways", ways::ALL.to_vec()));
    }
    Ok(ways::parse(&format!("hls://?ways={joined}")))
}

fn query(server: &str) -> Vec<(String, String)> {
    let q = server.split_once('?').map(|(_, q)| q).unwrap_or_default();
    q.split('&').filter(|kv| !kv.is_empty()).map(|kv| kv.split_once('=').unwrap_or((kv, ""))).map(|(k, v)| (k.to_string(), v.to_string())).collect()
}

fn set(pairs: &mut Vec<(String, String)>, key: &str, value: Option<String>) {
    match (pairs.iter().position(|(k, _)| k == key), value) {
        (Some(at), Some(v)) => pairs[at].1 = v,
        (None, Some(v)) => pairs.push((key.to_string(), v)),
        (Some(at), None) => {
            pairs.remove(at);
        }
        (None, None) => {}
    }
}

fn address(pairs: &[(String, String)]) -> String {
    if pairs.is_empty() {
        return "hls://".into();
    }
    let q: Vec<String> = pairs.iter().map(|(k, v)| format!("{k}={v}")).collect();
    format!("hls://?{}", q.join("&"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use godwinmix_protocol::destination::platform;

    fn link() -> &'static Platform {
        platform("hls").expect("the watch link platform")
    }

    fn w(list: &[&str]) -> Vec<String> {
        list.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn ways_are_written_beside_what_the_address_has() {
        let got = merge(link(), "hls://?viewer_key=abcdefghijklmnop&segment_ms=1000", Some(&w(&["webrtc", "llhls"])), Some(100)).unwrap();
        assert_eq!(got, "hls://?viewer_key=abcdefghijklmnop&segment_ms=1000&ways=webrtc,llhls,hls&part_ms=100");
    }

    #[test]
    fn every_way_leaves_ways_out_and_part_0_takes_parts_off() {
        let got = merge(link(), "hls://?ways=hls&part_ms=200", Some(&w(&["hls", "llhls", "webrtc", "fast"])), Some(0)).unwrap();
        assert_eq!(got, "hls://");
        assert_eq!(merge(link(), "", Some(&w(&["fast"])), None).unwrap(), "hls://?ways=fast,hls");
    }

    #[test]
    fn a_word_that_is_not_a_way_or_a_part_out_of_range_is_refused() {
        let e = merge(link(), "", Some(&w(&["quic"])), None).unwrap_err();
        assert!(e.message.contains("quic"), "{}", e.message);
        let e = merge(link(), "", None, Some(50)).unwrap_err();
        assert!(e.message.contains("100 to 333"), "{}", e.message);
        let e = merge(link(), "hls://?segment_ms=500", None, Some(300)).unwrap_err();
        assert!(e.message.contains("half"), "{}", e.message);
    }

    #[test]
    fn a_destination_that_is_not_a_watch_link_takes_no_ways() {
        let e = merge(platform("youtube").unwrap(), "rtmp://host/live", Some(&w(&["fast"])), None).unwrap_err();
        assert!(e.message.contains("watch link"), "{}", e.message);
    }
}

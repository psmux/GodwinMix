use super::full_pool::{count_pad, silent};
use super::*;

/// `with_sources` with the programme encoder left on demand, so nothing
/// encodes, because nothing here reads encoded frames.
///
/// The shared harness pins the encoder on for the tests that watch the
/// encoder tee, and the encoder it picks is whatever the machine offers.
/// On a Linux box with an Intel GPU that is `vah264enc`, and at this
/// canvas size it fails on the `snow` test pattern ("Failed to create
/// output buffer"). Its flow error went back up the raw tee into the
/// compositor and stopped the whole programme, so every take from the
/// third on counted no frames on any slot. That measured the encoder, not
/// the slot pool these tests are about.
async fn sources_without_encoder(ids: &[&str]) -> Mixer {
    let mut cfg = programme_config(crate::config::Accel::Software);
    cfg.program.encoder = "on-demand".into();
    with_sources_cfg(ids, cfg).await
}

/// True when the programme compositor has stopped: an end of stream on its
/// output, which is what a flow error from below leaves.
fn programme_stopped(mix: &Mixer) -> bool {
    mix.pool.compositor().static_pad("src").is_some_and(|p| p.pad_flags().contains(gst::PadFlags::EOS))
}

/// A source added to a full pool, then taken, is drawn: its frames reach the
/// compositor pad of the slot it was given.
#[tokio::test(flavor = "multi_thread")]
async fn a_source_added_to_a_full_pool_is_drawn_when_taken() {
    let ids = ["q0", "q1", "q2", "q3", "q4", "q5", "q6", "q7"];
    let mut mix = sources_without_encoder(&ids).await;
    mix.take(Some("q0".into()), None).unwrap();
    tokio::time::sleep(Duration::from_millis(300)).await;
    let late: SourceId = "late".into();
    let cfg: SourceConfig = toml::from_str("id = \"late\"\nuri = \"test://red\"\n").unwrap();
    mix.add_source(&cfg, None).unwrap();
    tokio::time::sleep(Duration::from_millis(500)).await;
    mix.take(Some(late.clone()), None).unwrap();
    let slot = mix.pool.slots().iter().find(|s| s.source() == Some(&late) && s.showing()).map(|s| s.pad().clone());
    let pad = slot.expect("the late source is on a slot that is showing");
    let frames = count_pad(&pad);
    tokio::time::sleep(Duration::from_secs(1)).await;
    let drawn = frames.load(Ordering::Relaxed);
    let eos = pad.pad_flags().contains(gst::PadFlags::EOS);
    mix.shutdown();
    assert!(drawn > 10, "the taken source's slot had {drawn} frames in a second (EOS {eos})");
}

/// Ten sources on eight slots, every one taken in turn twice over: whichever
/// slot a take lands on, the source taken is drawn there.
#[tokio::test(flavor = "multi_thread")]
async fn every_source_is_drawn_after_takes_move_every_slot() {
    let ids = ["r0", "r1", "r2", "r3", "r4", "r5", "r6", "r7"];
    let mut mix = sources_without_encoder(&ids).await;
    // Two that take a slot each and send nothing, as phones do at first.
    mix.add_source(&silent("quiet-0"), None).unwrap();
    mix.add_source(&silent("quiet-1"), None).unwrap();
    tokio::time::sleep(Duration::from_millis(500)).await;
    let mut dark = Vec::new();
    for round in 0..2 {
        for id in ids {
            let id: SourceId = id.into();
            mix.take(Some(id.clone()), None).unwrap();
            // Once on a Windows runner nothing was showing straight after a
            // take. A source that is not live is not drawn, so the message
            // says what state each source was in.
            let pad = mix.pool.slots().iter().find(|s| s.showing()).map(|s| s.pad().clone()).unwrap_or_else(|| {
                let states: Vec<String> = mix.sources.iter().map(|s| format!("{} {:?}", s.input.id, s.input.observed_state())).collect();
                panic!("no slot showing straight after taking {id} in round {round}; the sources: {states:?}")
            });
            let drawn = count_pad(&pad);
            tokio::time::sleep(Duration::from_millis(400)).await;
            let n = drawn.load(Ordering::Relaxed);
            if n < 4 {
                dark.push(format!("{id} in round {round}: {n} frames"));
            }
        }
    }
    let stopped = programme_stopped(&mix);
    mix.shutdown();
    assert!(dark.is_empty(), "taken and not drawn: {dark:?} (the programme compositor stopped: {stopped})");
}

//! The programme encoder failing mid stream, as `vah264enc` does on some
//! Intel GPUs when a frame is too busy for the buffer it allocated. The
//! failure is the encoder's and must stay the encoder's: the compositor keeps
//! drawing the programme, and the encode chain comes back, on the same
//! encoder or the next one the catalogue offers.

use super::*;

/// Every buffer into the encoder after the first `after` is refused with
/// `GST_FLOW_ERROR`, and the encoder posts the error a hardware encoder posts.
fn break_encoder(venc: &gst::Element, after: u64) -> Arc<std::sync::atomic::AtomicBool> {
    let failed = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let seen = std::sync::atomic::AtomicU64::new(0);
    let (flag, el) = (failed.clone(), venc.downgrade());
    venc.static_pad("sink").unwrap().add_probe(gst::PadProbeType::BUFFER, move |_, info| {
        if seen.fetch_add(1, Ordering::Relaxed) < after {
            return gst::PadProbeReturn::Ok;
        }
        if !flag.swap(true, Ordering::SeqCst) {
            if let Some(el) = el.upgrade() {
                let msg = gst::message::Error::builder(gst::LibraryError::Encode, "Failed to create output buffer")
                    .src(&el)
                    .build();
                let _ = el.post_message(msg);
            }
        }
        info.data = None;
        info.flow_res = Err(gst::FlowError::Error);
        gst::PadProbeReturn::Handled
    });
    failed
}

/// An encoder that fails on a frame costs the programme nothing: the
/// compositor keeps producing, and encoded frames come out of the encode chain
/// again within seconds.
#[tokio::test(flavor = "multi_thread")]
async fn a_failing_encoder_leaves_the_programme_running_and_comes_back() {
    fails_and_comes_back("always").await;
}

/// The same with the encoder on demand, held up by an output's lease: the
/// chain it joins when the lease comes is guarded too.
#[tokio::test(flavor = "multi_thread")]
async fn a_failing_encoder_on_demand_comes_back_for_its_consumer() {
    fails_and_comes_back("on-demand").await;
}

async fn fails_and_comes_back(policy: &str) {
    let _ = gst::init();
    let mut cfg = programme_config(crate::config::Accel::Software);
    cfg.program.encoder = policy.into();
    let (mut mix, handle, cmd_rx, _bus) = Mixer::build(cfg).expect("mixer builds");
    mix.start().expect("the programme starts");
    let src: SourceConfig = toml::from_str("id = \"busy\"\nuri = \"test://ball\"\n").unwrap();
    mix.add_source(&src, None).unwrap();
    let program = mix.program.clone();
    let vmix_src = program.by_name("vmix").expect("the programme compositor").static_pad("src").unwrap();
    let drawn = super::full_pool::count_pad(&vmix_src);
    let tee_sink = program.by_name("venc-tee").expect("the encoded programme tee").static_pad("sink").unwrap();
    let encoded = super::full_pool::count_pad(&tee_sink);
    let broke = break_encoder(&program.by_name("venc").expect("the programme encoder"), 15);
    let enc = mix.encoder_handle();
    let _lease = enc.lease("output");
    let thread = spawn(mix, cmd_rx, handle.clone());

    let slack = crate::plugin::harness::timing_slack();
    let until = Instant::now() + Duration::from_secs(10).mul_f64(slack);
    while !broke.load(Ordering::SeqCst) && Instant::now() < until {
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    assert!(broke.load(Ordering::SeqCst), "the encoder never saw enough frames to fail");

    // The programme, measured over the three seconds after the failure.
    tokio::time::sleep(Duration::from_millis(500)).await;
    let before = drawn.load(Ordering::Relaxed);
    tokio::time::sleep(Duration::from_secs(3)).await;
    let produced = drawn.load(Ordering::Relaxed) - before;
    let eos = vmix_src.pad_flags().contains(gst::PadFlags::EOS);

    // And the encoder, back within ten seconds.
    let after_fail = encoded.load(Ordering::Relaxed);
    let until = Instant::now() + Duration::from_secs(10).mul_f64(slack);
    while encoded.load(Ordering::Relaxed) < after_fail + 30 && Instant::now() < until {
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    let recovered = encoded.load(Ordering::Relaxed) - after_fail;
    let running = enc.is_running();
    let stats = enc.stats();
    let now_on = program.by_name("venc").and_then(|e| e.factory()).map(|f| f.name().to_string());
    eprintln!("{policy}: {produced} programme frames in 3 s after the failure, {recovered} encoded after it, encoding on {now_on:?}, {stats:?}");
    let _ = handle.send(Command::Shutdown);
    tokio::task::spawn_blocking(move || thread.join()).await.unwrap().unwrap();

    assert!(!eos, "the programme compositor went EOS when the encoder failed");
    assert!(produced > 45, "the programme drew {produced} frames in the 3 s after the encoder failed");
    assert!(recovered >= 30, "only {recovered} encoded frames after the failure; the encoder never came back");
    assert!(running, "the encoder is not running after the failure");
    assert_eq!(stats.failures, 1, "the failure is counted once: {stats:?}");
}

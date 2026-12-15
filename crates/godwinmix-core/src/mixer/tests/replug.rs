//! The cable pull of 2026-10-10 played to its end: after the replug a pull
//! source comes back live, stays live, and has its picture beside its sound.
//!
//! The restarted RTMP pull came back 35 seconds into the show, read live for
//! three seconds and then stalled again for fifteen. `livesync` had stamped
//! its picture on the programme's clock while its sound kept its own
//! timeline from zero, and the aligner added the programme's running time to
//! both: the picture was placed half a minute ahead. See
//! `plugin::kinds::livesync_clock`. The programme here is left up for a few
//! seconds before anything is added, because a programme at zero hides it.

use super::cable::Cable;
use super::heard::Heard;
use super::supervision::Rig;
use super::*;

/// Where the source's last picture and last sound sit on its own timeline,
/// and how far ahead of the programme its picture is placed, in ms. `None`
/// when no new picture has passed since the reading before (`last` is the
/// count of pictures then): the last picture's time is then a measure of the
/// gap since it, not of where pictures are placed. A loaded runner that
/// missed two and a half seconds of the camera's pictures read as a picture
/// placed 2.5 s off, on macOS and Windows alike.
fn placement(rig: &Rig, id: &str, last: &mut u64) -> Option<(i64, i64)> {
    let slot = rig.slot(id)?;
    let seen = slot.input.last_video.seen();
    if std::mem::replace(last, seen) == seen {
        return None;
    }
    let video = slot.input.last_video.running()?.nseconds() as i64;
    let audio = slot.input.last_audio.running()?.nseconds() as i64;
    let aligner = slot.aligner.as_ref()?;
    let now = rig.mix.running_time()?.nseconds() as i64;
    let ahead = video + aligner.offset()? - aligner.catch.total() - now;
    Some(((video - audio) / 1_000_000, ahead / 1_000_000))
}

/// Pull the cable under `uri` (which goes through `cable`) once the source is
/// live, put it back once the source has been restarted into the dead relay,
/// and watch for twelve seconds after it is live again. `lip` also holds the
/// last picture and the last sound to within two seconds of each other on the
/// source's own timeline; the RTSP test camera's sound can start seconds off
/// its picture by itself on a loaded machine, so it is not held to that.
async fn pull_and_replug(cable: &Cable, uri: &str, lip: bool) -> Option<()> {
    let mut cfg = programme_config(crate::config::Accel::Software);
    cfg.stall.restart_after_secs = 1;
    cfg.stall.connect_timeout_secs = 3;
    // Software decoding, so the picture is decoded the same on every machine.
    cfg.hardware.decode = crate::config::Accel::Software;
    cfg.hardware.encode = crate::config::Accel::Software;
    let (heard, _hearing) = Heard::start();
    let mut rig = Rig::new(cfg);
    rig.run(Duration::from_secs(6)).await;
    // The two seconds of the rig on 2026-10-10. Less, and a loaded CI runner
    // missing a second of frames reads as the fault.
    rig.add(&format!("id = \"far\"\nuri = \"{uri}\"\nstall_timeout_secs = 2.0\n"));
    rig.mix.take(Some("far".into()), None).unwrap();
    if rig.until("far", SourceState::Live, Duration::from_secs(30)).await.is_none() {
        rig.mix.shutdown();
        eprintln!("skipped: {uri} never went live here");
        return None;
    }
    cable.set(false);
    let stalled = rig.until("far", SourceState::Stalled, Duration::from_secs(10)).await;
    rig.run(Duration::from_secs(8)).await;
    let attempts = |rig: &Rig| rig.mix.source_attempts.get(&SourceId::from("far")).copied().unwrap_or(0);
    let restarts = attempts(&rig);
    cable.set(true);
    let back = rig.until("far", SourceState::Live, Duration::from_secs(40)).await;
    let tried = attempts(&rig);
    let came_back = heard.mark();

    let (mut worst, mut series, mut last) = ((0i64, 0i64), Vec::new(), 0u64);
    for _ in 0..24 {
        rig.run(Duration::from_millis(500)).await;
        let read = placement(&rig, "far", &mut last);
        series.push(read.map(|(_, ahead)| ahead));
        if let Some((apart, ahead)) = read {
            worst = (worst.0.max(apart.abs()), worst.1.max(ahead.abs()));
        }
    }
    let placed = series.iter().filter(|r| r.is_some()).count();
    eprintln!("{uri}: ms ahead each half second after coming back, None for no new picture: {series:?}");
    let (again, end) = (attempts(&rig).saturating_sub(tried), rig.state("far"));
    rig.mix.shutdown();

    assert!(stalled.is_some(), "{uri}: the pulled cable never read stalled");
    assert!(restarts >= 1, "{uri}: the stalled source was never restarted");
    assert!(back.is_some(), "{uri}: the source did not come back after the replug");
    // Why, from the mixer's own lines: a restart and the failure or stall
    // that armed it.
    let why = heard.since(came_back, "restart");
    assert_eq!(again, 0, "{uri}: it was restarted {again} times after coming back:\n  {}", why.join("\n  "));
    assert_eq!(end, Some(SourceState::Live), "{uri}: it was not live twelve seconds after coming back");
    // The programme's mixers run a second behind the clock, so a picture a
    // second either side of now is still drawn; the fault put it as far ahead
    // as the programme was old.
    assert!(placed >= 12, "{uri}: new pictures in only {placed} of 24 half seconds after coming back: {series:?}");
    assert!(worst.1 < 1000, "{uri}: the picture was placed {} ms off the programme's time; each half second: {series:?}", worst.1);
    assert!(!lip || worst.0 < 2000, "{uri}: picture and sound were {} ms apart on the source's timeline", worst.0);
    Some(())
}

fn free_port() -> u16 {
    (21040..21060)
        .find(|p| std::net::TcpListener::bind(("127.0.0.1", *p)).is_ok())
        .unwrap_or_else(|| std::net::TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port())
}

#[tokio::test(flavor = "multi_thread")]
async fn an_rtsp_camera_comes_back_from_a_pulled_cable_and_stays_on_time() {
    let port = free_port();
    let Some(_cam) = super::rtsp_live::Camera::serve(port) else { return };
    let cable = Cable::to(port, true);
    pull_and_replug(&cable, &format!("rtspt://127.0.0.1:{}/cam", cable.port), false).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn an_rtmp_pull_comes_back_from_a_pulled_cable_and_stays_on_time() {
    let upstream = free_port();
    let Some(server) = super::blackhole::serve(upstream) else {
        eprintln!("skipped: no ffmpeg to stand in for the RTMP server");
        return;
    };
    // Give the first ffmpeg time to open its port before the first pull.
    tokio::time::sleep(Duration::from_millis(1500)).await;
    let cable = Cable::to(upstream, true);
    pull_and_replug(&cable, &format!("rtmp://127.0.0.1:{}/live/far", cable.port), true).await;
    server.store(false, Ordering::SeqCst);
}

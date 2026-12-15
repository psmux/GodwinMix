//! The control surface an agent reaches: the REST routes and the MCP bridge
//! in front of them, `gmx mcp --http`, on real ports with a real core.
//!
//! Two faults a user on a Windows laptop hit while driving the mixer with
//! an agent: a file source's `uri` came back as a bare placeholder instead of
//! its path, over REST and over MCP alike; and the bridge reset the
//! connection on some calls even though the call itself took effect.

use godwinmix::control::{AppState, Engine};
use godwinmix::mcp::Server;
use godwinmix::mcp_http::{self, Shared};
use godwinmix_core::config::Config;
use godwinmix_core::mixer::{self, Mixer};
use godwinmix_protocol::scope::Profile;
use serde_json::{json, Value};
use std::sync::Arc;

/// A two second clip from elements every GStreamer install has.
fn write_clip(name: &str) -> String {
    let _ = gstreamer::init();
    let dir = std::env::temp_dir().join(format!("gmx-bridge-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("a temp folder");
    // The path as the platform spells it, backslashes and all on Windows,
    // because that is what a user pastes.
    let path = dir.join("my clip.avi").display().to_string();
    let location = path.replace('\\', "/");
    let desc = format!(
        "videotestsrc num-buffers=50 ! video/x-raw,width=320,height=180,framerate=25/1 ! jpegenc ! \
         avimux ! filesink location=\"{location}\""
    );
    use gstreamer::prelude::*;
    let pipeline = gstreamer::parse::launch(&desc).expect("a pipeline");
    pipeline.set_state(gstreamer::State::Playing).expect("playing");
    let done = pipeline.bus().unwrap().timed_pop_filtered(
        gstreamer::ClockTime::from_seconds(20),
        &[gstreamer::MessageType::Eos, gstreamer::MessageType::Error],
    );
    let _ = pipeline.set_state(gstreamer::State::Null);
    assert_eq!(done.map(|m| m.type_()), Some(gstreamer::MessageType::Eos), "writing the clip");
    path
}

/// A core on a port of its own. Answers its base URL.
async fn core() -> String {
    let _ = gstreamer::init();
    let mut cfg: Config = toml::from_str("").expect("an empty config is every default");
    cfg.canvas.width = 320;
    cfg.canvas.height = 180;
    cfg.canvas.fps = godwinmix_core::config::FrameRate::whole(15);
    cfg.sources =
        vec![toml::from_str("id = \"cam1\"\ntype = \"test/source\"\nuri = \"test://smpte\"\n").unwrap()];
    let (mut mix, handle, cmd_rx, _bus) = Mixer::build(cfg.clone()).expect("building the mixer");
    mix.start().expect("starting the mixer");
    let multiview = mix.multiview_handle();
    let preview = mix.preview_handle();
    let encoder = mix.encoder_handle();
    std::mem::forget(mixer::spawn(mix, cmd_rx, handle.clone()));
    let scenes = godwinmix_core::scene::server::SceneServer::in_memory(
        godwinmix_core::caps::CanvasCaps::new(&cfg.canvas),
    );
    let app = AppState::new(
        &cfg,
        Engine {
            mixer: handle.clone(),
            multiview,
            preview,
            encoder,
            library: Arc::new(godwinmix_core::media::MediaLibrary::new(cfg.media.clone())),
            converter: Arc::new(godwinmix_core::convert::Converter::new(handle.clone(), 1, 5)),
            quit: Arc::new(tokio::sync::Notify::new()),
            scenes,
            plugins: godwinmix_core::plugin::supervisor::Supervisor::detached(),
        },
        false,
    );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.expect("a port");
    let address = listener.local_addr().expect("the port it picked");
    tokio::spawn(async move {
        let _ = godwinmix::control::serve_on(listener, app).await;
    });
    format!("http://{address}")
}

/// `gmx mcp --http` in front of `base`. Answers the `/mcp` URL.
async fn bridge(base: &str) -> String {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("a port");
    let address = listener.local_addr().unwrap();
    drop(listener);
    let shared = Shared {
        server: Arc::new(Server::new(base, None, Profile::Standard)),
        pushes: tokio::sync::broadcast::channel(4).0,
    };
    let addr = address.to_string();
    tokio::spawn(async move {
        let _ = mcp_http::serve(&addr, shared).await;
    });
    for _ in 0..100 {
        if tokio::net::TcpStream::connect(address).await.is_ok() {
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(20)).await;
    }
    format!("http://{address}/mcp")
}

fn tool(id: u64, name: &str, arguments: Value) -> Value {
    json!({ "jsonrpc": "2.0", "id": id, "method": "tools/call",
            "params": { "name": name, "arguments": arguments } })
}

/// The text of a tool's answer, parsed back into JSON.
fn answer_of(reply: &Value) -> Value {
    assert!(reply["result"]["isError"] != json!(true), "the tool failed: {reply}");
    let text = reply["result"]["content"][0]["text"].as_str().expect("a text answer");
    serde_json::from_str(text).unwrap_or_else(|_| panic!("JSON in the answer: {text}"))
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_file_source_keeps_its_path_over_rest_and_mcp() {
    let clip = write_clip("uri");
    let base = core().await;
    let http = reqwest::Client::new();

    // Added over REST, the way the UI and `gmx` add one.
    let added: Value = http
        .post(format!("{base}/api/v1/sources"))
        .json(&json!({ "id": "clip", "uri": clip }))
        .send()
        .await
        .expect("REST answers")
        .json()
        .await
        .expect("JSON");
    assert_eq!(added["uri"], json!(clip), "source.add's answer: {added}");

    let listed: Value =
        http.get(format!("{base}/api/v1/sources")).send().await.unwrap().json().await.unwrap();
    let row = listed.as_array().unwrap().iter().find(|s| s["id"] == "clip").cloned();
    assert_eq!(row.as_ref().map(|r| r["uri"].clone()), Some(json!(clip)), "REST list: {listed}");

    let one: Value =
        http.get(format!("{base}/api/v1/sources/clip")).send().await.unwrap().json().await.unwrap();
    assert_eq!(one["uri"], json!(clip), "REST get: {one}");

    // Over MCP, in process and through the HTTP bridge.
    let server = Server::new(&base, None, Profile::Standard);
    let reply = server.handle(&tool(1, "list_sources", json!({})).to_string()).await.unwrap();
    let rows = answer_of(&reply);
    let row = rows.as_array().unwrap().iter().find(|s| s["id"] == "clip").cloned();
    assert_eq!(row.map(|r| r["uri"].clone()), Some(json!(clip)), "MCP list_sources: {rows}");

    let mcp = bridge(&base).await;
    let reply: Value = http
        .post(&mcp)
        .json(&tool(2, "list_sources", json!({})))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let rows = answer_of(&reply);
    let row = rows.as_array().unwrap().iter().find(|s| s["id"] == "clip").cloned();
    assert_eq!(row.map(|r| r["uri"].clone()), Some(json!(clip)), "bridge list_sources: {rows}");

    // A camera with a key in its address is still shown without it.
    let keyed: Value = http
        .post(format!("{base}/api/v1/sources"))
        .json(&json!({ "id": "cdn", "uri": "rtmp://user:pw@ingest.example.com/app/secretkey" }))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let shown = keyed["uri"].as_str().unwrap_or_default().to_string();
    assert!(!shown.contains("secretkey") && !shown.contains("pw"), "a key leaked: {keyed}");
}

/// One HTTP/1.1 exchange on `stream`, read by the answer's own
/// Content-Length. Answers the status and the body, or the I/O error.
async fn exchange(
    stream: &mut tokio::net::TcpStream,
    body: &[u8],
    close: bool,
) -> std::io::Result<(u16, Vec<u8>)> {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    let head = format!(
        "POST /mcp HTTP/1.1\r\nHost: 127.0.0.1\r\nContent-Type: application/json\r\n\
         Accept: application/json, text/event-stream\r\nContent-Length: {}\r\n{}\r\n",
        body.len(),
        if close { "Connection: close\r\n" } else { "" }
    );
    let mut request = head.into_bytes();
    request.extend_from_slice(body);
    stream.write_all(&request).await?;
    let mut got = Vec::new();
    let mut chunk = [0u8; 16384];
    loop {
        if let Some(end) = got.windows(4).position(|w| w == b"\r\n\r\n") {
            let head = String::from_utf8_lossy(&got[..end]).to_string();
            let length: usize = head
                .lines()
                .find_map(|l| {
                    let (k, v) = l.split_once(':')?;
                    k.eq_ignore_ascii_case("content-length").then(|| v.trim().parse().ok())?
                })
                .expect("every answer carries a Content-Length");
            if got.len() >= end + 4 + length {
                assert_eq!(got.len(), end + 4 + length, "no bytes past the declared length");
                let status = head[9..12].parse().unwrap();
                return Ok((status, got[end + 4..].to_vec()));
            }
        }
        let n = stream.read(&mut chunk).await?;
        if n == 0 {
            return Err(std::io::Error::new(std::io::ErrorKind::UnexpectedEof, "closed mid answer"));
        }
        got.extend_from_slice(&chunk[..n]);
    }
}

/// The calls a user's agent made when the bridge seemed to reset: the two
/// named in the report, and the ones around them.
fn round(i: usize) -> Vec<Value> {
    vec![
        tool(1, "core_info", json!({})),
        tool(2, "create_scene_from", json!({ "sources": ["cam1"], "name": format!("Hammer {i}") })),
        tool(3, "list_sources", json!({})),
        tool(4, "list_scenes", json!({})),
        json!({ "jsonrpc": "2.0", "id": 5, "method": "ping" }),
    ]
}

/// What `godwinmix` and `gmx mcp --http` were suspected of: dropping the
/// socket before reading the whole request, a wrong Content-Length, closing
/// a keep-alive connection under a request, or a panicking task. Each would
/// show up here as an error or a short answer on a connection the bridge
/// had no reason to close.
///
/// A user on a Windows laptop saw WinError 10054 on 2 of about 10 calls.
/// That machine runs a filter that resets loopback connections at random
/// when one side closes, whatever program is at either end, so a
/// `Connection: close` exchange there can fail without any fault here. The
/// close half of this test therefore runs a plain server through the same
/// client as a control and fails only when the bridge does worse than it.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_bridge_answers_every_call_whole_on_one_connection_and_on_fresh_ones() {
    let base = core().await;
    let mcp = bridge(&base).await;
    let addr = mcp.trim_start_matches("http://").trim_end_matches("/mcp").to_string();

    // One connection, kept alive, for every call: it must never be closed
    // under a request, and every answer must be whole.
    let mut stream = tokio::net::TcpStream::connect(&addr).await.unwrap();
    for i in 0..10 {
        for call in round(i) {
            let (status, body) = exchange(&mut stream, call.to_string().as_bytes(), false)
                .await
                .unwrap_or_else(|e| panic!("round {i}, {}: {e}", call["params"]["name"]));
            assert_eq!(status, 200);
            let reply: Value = serde_json::from_slice(&body).expect("a whole JSON answer");
            assert!(reply.get("result").is_some(), "{reply}");
            if call["method"] == "tools/call" {
                answer_of(&reply);
            }
        }
    }

    // A fresh connection per call, closed by the server after its answer,
    // which is how Python's urllib calls. Compared with a control server.
    let control = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let control_addr = control.local_addr().unwrap().to_string();
    tokio::spawn(async move {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};
        while let Ok((mut s, _)) = control.accept().await {
            tokio::spawn(async move {
                let mut got = Vec::new();
                let mut chunk = [0u8; 4096];
                while !got.windows(4).any(|w| w == b"\r\n\r\n") {
                    match s.read(&mut chunk).await {
                        Ok(0) | Err(_) => return,
                        Ok(n) => got.extend_from_slice(&chunk[..n]),
                    }
                }
                let body = "x".repeat(1500);
                let _ = s
                    .write_all(
                        format!(
                            "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                            body.len()
                        )
                        .as_bytes(),
                    )
                    .await;
            });
        }
    });
    let (mut bridge_failed, mut control_failed, mut calls) = (0, 0, 0);
    for i in 0..10 {
        for call in round(100 + i) {
            calls += 1;
            let mut s = tokio::net::TcpStream::connect(&addr).await.unwrap();
            match exchange(&mut s, call.to_string().as_bytes(), true).await {
                Ok((status, body)) => {
                    assert_eq!(status, 200);
                    serde_json::from_slice::<Value>(&body).expect("a whole JSON answer");
                }
                Err(_) => bridge_failed += 1,
            }
            let mut c = tokio::net::TcpStream::connect(&control_addr).await.unwrap();
            if exchange(&mut c, b"{}", true).await.is_err() {
                control_failed += 1;
            }
        }
    }
    assert!(
        bridge_failed <= control_failed + calls / 10,
        "the bridge failed {bridge_failed} of {calls} fresh connections, a plain server \
         {control_failed}: more than this machine's own resets explain"
    );
}

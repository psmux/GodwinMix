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

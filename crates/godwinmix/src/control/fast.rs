//! `/fast/<output>`: the fast mode, a WebSocket carrying a `whep/output`'s
//! encoded frames for the watch page to decode with WebCodecs.
//!
//! Let in as `/whep/<output>` lets a viewer in: the output's viewer key
//! (`?key=`) or a control token with the read scope. The first message is
//! the hello (codecs, size, this machine's clock), then one binary message
//! per frame (`godwinmix_core::whep::fast`). The page may send, as text:
//!
//! | Message | Answer |
//! |---|---|
//! | `{"type":"ping","t":<its clock>}` | `{"type":"pong","t":..,"server_us":..}`, for the delay shown |
//! | `{"type":"skip"}` | nothing more until the next keyframe: it fell behind |

use std::collections::HashMap;
use std::sync::Arc;

use axum::extract::ws::{Message, WebSocket, WebSocketUpgrade};
use axum::extract::{Path, Query, State};
use axum::http::HeaderMap;
use axum::response::Response;
use axum::routing::get;
use axum::Router;
use futures_util::{SinkExt, StreamExt};
use godwinmix_core::whep::{self, fast};
use serde_json::{json, Value};

use crate::control::Ctx;

pub fn router(ctx: Ctx) -> Router<Ctx> {
    Router::new().route("/fast/{target}", get(open)).with_state(ctx)
}

async fn open(
    State(ctx): State<Ctx>,
    Path(target): Path<String>,
    Query(query): Query<HashMap<String, String>>,
    headers: HeaderMap,
    ws: WebSocketUpgrade,
) -> Response {
    if let Err(r) = super::whep::let_in(&ctx, &target, &headers, &query) {
        return *r;
    }
    match whep::hub(&target) {
        Ok(hub) => ws.on_upgrade(move |socket| serve(socket, hub)),
        Err(r) => super::whep::refuse(r.status, &r.message),
    }
}

/// One fast mode viewer, until either side goes.
pub async fn serve(socket: WebSocket, hub: Arc<fast::Hub>) {
    let (id, mut frames) = hub.join();
    let (mut tx, mut inbox) = socket.split();
    let mut told = hub.shape().video.is_some();
    if tx.send(Message::Text(hub.hello().to_string().into())).await.is_err() {
        hub.leave(id);
        return;
    }
    loop {
        tokio::select! {
            f = frames.recv() => {
                let Some(f) = f else { break };
                if !told && f.kind == fast::VIDEO && f.key {
                    told = hub.shape().video.is_some();
                    let _ = tx.send(Message::Text(hub.hello().to_string().into())).await;
                }
                if tx.send(Message::Binary(f.wire.clone())).await.is_err() {
                    break;
                }
            }
            m = inbox.next() => match m {
                Some(Ok(Message::Text(t))) => {
                    if let Some(reply) = answer(&hub, id, &t) {
                        if tx.send(Message::Text(reply.to_string().into())).await.is_err() {
                            break;
                        }
                    }
                }
                Some(Ok(Message::Close(_))) | Some(Err(_)) | None => break,
                Some(Ok(_)) => {}
            }
        }
    }
    hub.leave(id);
}

/// What a text message from the page asks for.
pub fn answer(hub: &fast::Hub, id: u64, text: &str) -> Option<Value> {
    let m: Value = serde_json::from_str(text).ok()?;
    match m["type"].as_str()? {
        "ping" => Some(json!({ "type": "pong", "t": m["t"], "server_us": fast::wall_us() })),
        "skip" => {
            hub.skip(id);
            None
        }
        _ => None,
    }
}

//! A channel's watch link over WebRTC and the fast mode, and what the watch
//! page asks before it picks a way. The viewer is let in here with the same
//! key its HLS takes; the request goes on to the packager, which holds the
//! frames.
//!
//! | Route | Goes to the packager as |
//! |---|---|
//! | `POST /whep/channel/<channel>/<link>` | `POST /whep/<link>` |
//! | `DELETE /whep/channel/<channel>/<link>/<session>` | `DELETE /whep/<link>/<session>` |
//! | `GET /fast/channel/<channel>/<link>` | the WebSocket `/fast/<link>`, carried both ways |
//! | `GET /watch/ways/<channel>/<link>` | answered here: the ways offered |
//! | `GET /watch/clock` | answered here: this machine's clock |

use super::channel::key;
use super::serve::{pass_on, StationDoor};
use super::ways;
use crate::control::hls::{auth, refuse};
use crate::station::packager::wire::SHOW_HEADER;
use crate::station::state::Station;
use axum::extract::ws::WebSocketUpgrade;
use axum::extract::{FromRequestParts, Path, Request, State};
use axum::http::{header, HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{delete, get, post};
use axum::{Json, Router};
use godwinmix_core::whep::fast::wall_us;
use serde_json::json;
use std::sync::Arc;

pub fn router(st: Arc<Station>) -> Router {
    Router::new()
        .route("/whep/channel/{channel}/{destination}", post(offer))
        .route("/whep/channel/{channel}/{destination}/{session}", delete(end))
        .route("/fast/channel/{channel}/{destination}", get(fast))
        .route("/watch/ways/{channel}/{destination}", get(offered))
        .route("/watch/clock", get(clock))
        .with_state(st)
}

/// The link's viewer let in, or the refusal.
fn admit(st: &Arc<Station>, channel: &str, destination: &str, req: &Request) -> Result<(String, String), Response> {
    let (show, output) = key(channel, destination);
    let Some(stream) = st.direct.hls.stream(&show, &output) else {
        let message = format!("Channel {channel} has no watch link `{destination}` running now.");
        return Err(refuse(StatusCode::NOT_FOUND, message, json!({ "channel": channel, "destination": destination })));
    };
    auth::admit(&StationDoor(st.clone()), &stream, req).map_err(|r| *r)?;
    Ok((show, output))
}

async fn offer(State(st): State<Arc<Station>>, Path((channel, destination)): Path<(String, String)>, req: Request) -> Response {
    if !ways::offered_here(&st, &channel, &destination).contains(&ways::WEBRTC) {
        return off(&channel, &destination, "WebRTC");
    }
    let (show, output) = match admit(&st, &channel, &destination, &req) {
        Ok(k) => k,
        Err(r) => return r,
    };
    let mut answer = pass_on(&st, req, &show, &output, &format!("/whep/{output}")).await;
    let moved = answer.headers().get(header::LOCATION).and_then(|v| v.to_str().ok()).and_then(|l| l.rsplit('/').next().map(str::to_string));
    if let Some(session) = moved.and_then(|session| HeaderValue::from_str(&format!("/whep/channel/{channel}/{destination}/{session}")).ok()) {
        answer.headers_mut().insert(header::LOCATION, session);
    }
    answer
}

async fn end(State(st): State<Arc<Station>>, Path((channel, destination, session)): Path<(String, String, String)>, req: Request) -> Response {
    let (show, output) = match admit(&st, &channel, &destination, &req) {
        Ok(k) => k,
        Err(r) => return r,
    };
    pass_on(&st, req, &show, &output, &format!("/whep/{output}/{session}")).await
}

async fn fast(State(st): State<Arc<Station>>, Path((channel, destination)): Path<(String, String)>, req: Request) -> Response {
    if !ways::offered_here(&st, &channel, &destination).contains(&ways::FAST) {
        return off(&channel, &destination, "the fast mode");
    }
    let (show, output) = match admit(&st, &channel, &destination, &req) {
        Ok(k) => k,
        Err(r) => return r,
    };
    let Some((addr, secret)) = st.direct.hls.packager() else {
        return refuse(StatusCode::SERVICE_UNAVAILABLE, "the station's packager is starting; try again in a second.".into(), json!({}));
    };
    let (mut parts, _) = req.into_parts();
    let ws = match WebSocketUpgrade::from_request_parts(&mut parts, &()).await {
        Ok(ws) => ws,
        Err(r) => return r.into_response(),
    };
    let up = connect(addr, &output, &show, &secret).await;
    match up {
        Ok(upstream) => ws.on_upgrade(move |client| crate::station::relay::pipe::pump(client, upstream)),
        Err(e) => refuse(StatusCode::SERVICE_UNAVAILABLE, e, json!({ "retry": true })),
    }
}

fn off(channel: &str, destination: &str, way: &str) -> Response {
    let message = format!("Channel {channel}'s watch link `{destination}` does not offer {way}. The operator chooses the ways in the link's settings.");
    refuse(StatusCode::FORBIDDEN, message, json!({ "ways": [] }))
}

async fn offered(State(st): State<Arc<Station>>, Path((channel, destination)): Path<(String, String)>) -> Response {
    let Some(server) = ways::server_of(&st, &channel, &destination) else {
        let message = format!("Channel {channel} has no watch link `{destination}`.");
        return refuse(StatusCode::NOT_FOUND, message, json!({ "channel": channel, "destination": destination }));
    };
    let answer = ways::answer(&server, godwinmix_core::preview::whep::available());
    ([(header::CACHE_CONTROL, "no-store")], Json(answer)).into_response()
}

async fn clock() -> Response {
    ([(header::CACHE_CONTROL, "no-store")], Json(json!({ "server_us": wall_us() }))).into_response()
}

/// The packager's fast mode socket for one link, Nagle off on the way.
async fn connect(addr: std::net::SocketAddr, output: &str, show: &str, secret: &str) -> Result<crate::station::relay::pipe::Upstream, String> {
    use tokio_tungstenite::tungstenite::client::IntoClientRequest;
    let mut request = format!("ws://{addr}/fast/{output}").into_client_request().map_err(|e| e.to_string())?;
    let h = request.headers_mut();
    h.insert(SHOW_HEADER, HeaderValue::from_str(show).map_err(|e| e.to_string())?);
    h.insert(header::AUTHORIZATION, HeaderValue::from_str(&format!("Bearer {secret}")).map_err(|e| e.to_string())?);
    let (ws, _) = tokio_tungstenite::connect_async_with_config(request, None, true)
        .await
        .map_err(|e| format!("the packager did not open the fast mode: {e}"))?;
    Ok(ws)
}

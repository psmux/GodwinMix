//! The packager's side of a watch link's WebRTC and fast mode viewers. The
//! station has already let the viewer in with the link's key; these routes
//! take the station's word (its secret) and the link from
//! [`SHOW_HEADER`] and the path, as the HLS routes here do.
//!
//! | Route | Answer |
//! |---|---|
//! | `POST /whep/{output}` | `201`, the SDP answer, `Location: /whep/{output}/{session}` |
//! | `DELETE /whep/{output}/{session}` | `200`, the session ends |
//! | `GET /fast/{output}` | the fast mode WebSocket |

use super::serve::{not_the_station, PackagerDoor};
use super::wire::SHOW_HEADER;
use crate::control::hls::refuse;
use axum::extract::ws::WebSocketUpgrade;
use axum::extract::{Path, State};
use axum::http::{header, HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{delete, get, post};
use axum::Router;
use serde_json::json;
use std::sync::Arc;

pub fn router(door: PackagerDoor) -> Router {
    Router::new()
        .route("/whep/{output}", post(offer))
        .route("/whep/{output}/{session}", delete(end))
        .route("/fast/{output}", get(fast))
        .with_state(door)
}

type Slot = Arc<super::live::Slot>;

fn slot(door: &PackagerDoor, headers: &HeaderMap, output: &str) -> Result<Slot, Response> {
    if !door.station(headers) {
        return Err(not_the_station());
    }
    let show = headers.get(SHOW_HEADER).and_then(|v| v.to_str().ok()).unwrap_or_default();
    door.outputs.live(show, output).ok_or_else(|| {
        let message = format!("{show} has no watch link `{output}` in the packager now.");
        refuse(StatusCode::NOT_FOUND, message, json!({ "show": show, "output": output }))
    })
}

fn unavailable(why: String) -> Response {
    refuse(StatusCode::SERVICE_UNAVAILABLE, why, json!({ "retry": true }))
}

async fn offer(State(door): State<PackagerDoor>, Path(output): Path<String>, headers: HeaderMap, body: String) -> Response {
    let slot = match slot(&door, &headers, &output) {
        Ok(s) => s,
        Err(r) => return r,
    };
    let made = tokio::task::spawn_blocking(move || {
        let live = slot.live()?;
        live.server.offer(&body).map_err(|r| r.message)
    })
    .await;
    match made {
        Ok(Ok((session, answer))) => {
            let location = format!("/whep/{output}/{session}");
            let headers = [(header::CONTENT_TYPE, "application/sdp".to_string()), (header::LOCATION, location)];
            (StatusCode::CREATED, headers, answer).into_response()
        }
        Ok(Err(why)) => unavailable(why),
        Err(e) => unavailable(format!("the WebRTC offer was not handled: {e}")),
    }
}

async fn end(State(door): State<PackagerDoor>, Path((output, session)): Path<(String, String)>, headers: HeaderMap) -> Response {
    let slot = match slot(&door, &headers, &output) {
        Ok(s) => s,
        Err(r) => return r,
    };
    let ended = tokio::task::spawn_blocking(move || slot.current().is_some_and(|l| l.server.end(&session))).await;
    match ended {
        Ok(true) => StatusCode::OK.into_response(),
        _ => refuse(StatusCode::NOT_FOUND, "no WebRTC session by that name; it may have ended already.".into(), json!({})),
    }
}

async fn fast(State(door): State<PackagerDoor>, Path(output): Path<String>, headers: HeaderMap, ws: WebSocketUpgrade) -> Response {
    let slot = match slot(&door, &headers, &output) {
        Ok(s) => s,
        Err(r) => return r,
    };
    match tokio::task::spawn_blocking(move || slot.live()).await {
        Ok(Ok(live)) => {
            let hub = live.server.hub.clone();
            drop(live);
            ws.on_upgrade(move |socket| crate::control::fast::serve(socket, hub))
        }
        Ok(Err(why)) => unavailable(why),
        Err(e) => unavailable(format!("the fast mode was not opened: {e}")),
    }
}

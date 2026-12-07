//! `/watch/links/<channel>`: the links a channel's viewers see now, for the
//! watch page at `/watch/`.
//!
//! Open, with no token, because the watch page is for viewers and these are
//! the links the operator chose to show them. Hidden links are never in it.
//! The page asks again every few seconds while it is open; nothing runs when
//! no page is open.

use axum::extract::{Path, State};
use axum::http::{header, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::{Json, Router};
use serde_json::json;

use crate::control::Ctx;

pub fn router(ctx: Ctx) -> Router<Ctx> {
    Router::new().route("/watch/links/{channel}", get(links)).with_state(ctx)
}

async fn links(State(ctx): State<Ctx>, Path(channel): Path<String>) -> Response {
    match ctx.app.channels.shown_links(&channel) {
        Some(links) => {
            ([(header::CACHE_CONTROL, "no-store")], Json(json!({ "channel": channel, "links": links }))).into_response()
        }
        None => (
            StatusCode::NOT_FOUND,
            Json(json!({ "error": format!("no channel '{channel}' on this mixer. Open the watch link the operator shared again.") })),
        )
            .into_response(),
    }
}

//! Every method the core implements, as rows in a table.
//!
//! This is the only place a method is declared. The `/rpc` dispatcher, the
//! `/api/v1` router, `protocol.json` and the MCP tool list are all built from
//! what is here, so a method cannot exist on one surface and not another.
//!
//! The descriptions on the MCP bindings are long on purpose: they are an
//! agent's only manual for the mixer, and the two profiles are budgeted in
//! bytes by a test in mcp.rs, which fails rather than letting them grow.

use godwinmix_protocol::error::{ErrorCode, RpcError};
use godwinmix_protocol::method::{any_object, schema_of, Handler, MethodDef, Registry, Tier};
use godwinmix_protocol::requests::*;
use godwinmix_protocol::scope::Scope;
use godwinmix_protocol::types::*;
use crate::control::call::Call;
use serde_json::{json, Value};
use std::future::Future;
use std::sync::Arc;

pub mod agent;
mod audio;
mod replay;
mod agent_setup;
pub mod channel_destinations;
mod channels;
mod channel_links;
mod accounts;
mod devices;
mod feeds;
mod shows;
pub mod config;
mod filters;
pub(crate) mod fx;
mod lut;
mod sfx;
pub(crate) mod gallery;
pub mod lifecycle;
pub mod network;
mod media;
mod media_folders;
pub(crate) mod media_org;
mod media_refs;
mod media_refs_files;
mod media_refs_live;
mod media_refs_map;
mod paths;
mod nodes;
mod hls_sign;
mod outputs;
mod output_stop;
mod preview;
pub(crate) mod plugins;
mod plugin_gallery;
mod presence;
mod prompter;
pub mod ui_style;
mod guests;
pub mod presets;
pub mod renditions;
pub(crate) mod program;
pub mod project;
pub(crate) mod scenes;
mod setup;
mod sources;
pub mod task_request;
mod tasks;
mod templates;
mod vitals;

/// Wrap an async function as a handler, so a registration reads as one thing.
pub(crate) fn handler<F, Fut>(f: F) -> Handler<Call>
where
    F: Fn(Call, Value) -> Fut + Send + Sync + 'static,
    Fut: Future<Output = Result<Value, RpcError>> + Send + 'static,
{
    Arc::new(move |call, params| Box::pin(f(call, params)))
}

/// Turn a serialisable answer into the body a method returns.
pub(crate) fn body<T: serde::Serialize>(value: T) -> Result<Value, RpcError> {
    serde_json::to_value(value).map_err(|e| RpcError::internal(format!("encoding the answer: {e}")))
}

/// The whole table.
///
/// A pure function: it builds every handler without touching a mixer, which
/// is what lets `godwinmix --api-info` print the protocol on a machine with
/// no GStreamer and no configuration.
pub fn registry() -> Registry<Call> {
    let mut reg = Registry::new();
    register_core(&mut reg);
    register_introspection(&mut reg);
    lifecycle::register(&mut reg);
    network::register(&mut reg);
    paths::register(&mut reg);
    program::register(&mut reg);
    sources::register(&mut reg);
    outputs::register(&mut reg);
    hls_sign::register(&mut reg);
    output_stop::register(&mut reg);
    channel_destinations::register(&mut reg);
    media::register(&mut reg);
    media_org::register(&mut reg);
    media_folders::register(&mut reg);
    templates::register(&mut reg);
    fx::register(&mut reg);
    lut::register(&mut reg);
    sfx::register(&mut reg);
    gallery::register(&mut reg);
    tasks::register(&mut reg);
    agent::register(&mut reg);
    agent_setup::register(&mut reg);
    filters::register(&mut reg);
    audio::register(&mut reg);
    replay::register(&mut reg);
    scenes::register(&mut reg);
    presence::register(&mut reg);
    prompter::register(&mut reg);
    guests::register(&mut reg);
    preview::register(&mut reg);
    plugins::register(&mut reg);
    plugin_gallery::register(&mut reg);
    channels::register(&mut reg);
    channels::register_certificate(&mut reg);
    channel_links::register(&mut reg);
    nodes::register(&mut reg);
    presets::register(&mut reg);
    ui_style::register(&mut reg);
    project::register(&mut reg);
    renditions::register(&mut reg);
    shows::register(&mut reg);
    config::register(&mut reg);
    devices::register(&mut reg);
    accounts::register(&mut reg);
    vitals::register(&mut reg);
    crate::machine::methods::register(&mut reg);
    crate::headend::methods::register(&mut reg);
    feeds::register(&mut reg);
    setup::register(&mut reg);
    crate::observe::register(&mut reg);
    // Last, so it sees every method: the station's tools and a tool for
    // everything else that has none.
    godwinmix_protocol::mcp_bindings::bind(&mut reg);
    // Other modules add their own here. One line each, and they land on
    // /rpc, /api/v1, protocol.json and the tool list together. See
    // the README in `godwinmix-protocol`.
    reg
}

fn register_core(reg: &mut Registry<Call>) {
    reg.register(
        MethodDef::new(
            "core.info",
            Scope::Read,
            "What this core is, what it can do, and where its edges are.",
            handler(|call: Call, _| async move {
                body(CoreInfo {
                    core: "godwinmix".into(),
                    version: env!("CARGO_PKG_VERSION").into(),
                    api_level: godwinmix_protocol::API_LEVEL,
                    api_compatible: godwinmix_protocol::API_COMPATIBLE,
                    features: call.app.features.as_ref().clone(),
                    limits: call.app.limits.clone(),
                    canvas: call.app.canvas,
                    token: Some(call.token.info()),
                    client_id: Some(call.client.clone()),
                    rehearsal: call.app.rehearsal,
                    ui: presets::ui_defaults(),
                    supervised: lifecycle::supervised(),
                    restart: lifecycle::restart_info(),
                    tls: crate::tls::info(),
                    executable: std::env::current_exe().ok().map(|p| p.display().to_string()),
                    started_ms: Some(lifecycle::started_ms()),
                })
            }),
        )
        .result(schema_of::<CoreInfo>)
        .tool(
            "core_info",
            Tier::Search,
            "Version, api_level, canvas size, the features this build has (multiview, \
             snapshot, uploads, browser) and the limits. Read it once at the start if you \
             need to know whether snapshots or uploads exist here before trying them.",
        ),
    );

    reg.register(
        MethodDef::new(
            "core.api",
            Scope::Read,
            "Every method, event and type as JSON Schema. The same document as \
             protocol.json and `godwinmix --api-info`.",
            handler(|_call: Call, _| async move { Ok(crate::control::descriptor().clone()) }),
        )
        .result(any_object),
    );

    reg.register(
        MethodDef::new(
            "core.status",
            Scope::Read,
            "The full state: programme, every source, every output, the multiview grid, \
             the encoder backend and any ad break.",
            handler(|call: Call, _| async move {
                let status = call.app.mixer.status().await.map_err(|e| call.mixer_error(e))?;
                body(status)
            }),
        )
        .result(schema_of::<MixerStatus>)
        .tool(
            "status",
            Tier::Search,
            "Full snapshot of the mixer: what is on programme, every source with its id, \
             name, URL, connection state and whether it has video and audio right now, \
             every output with its state and reconnect count, the encoder backend, and any \
             ad break. Use it after a change to confirm it happened. Prefer `agent_state` \
             when you are deciding what to put on air, because it is smaller and carries \
             motion scores.",
        ),
    );

    reg.register(
        MethodDef::new(
            "core.subscribe",
            Scope::Read,
            "Subscribe to the event stream. WebSocket only: the core answers \
             event/snapshot then deltas, ending every batch with event/flush.",
            handler(|call: Call, _| async move {
                Err(RpcError::new(
                    ErrorCode::NotInState,
                    format!(
                        "core.subscribe needs a connection that stays open, and {} is not one. \
                         Open a WebSocket to /rpc and send it there.",
                        call.method
                    ),
                ))
            }),
        )
        .params(schema_of::<SubscribeRequest>)
        .result(schema_of::<SubscribeResult>)
        .mutating(false)
        .no_rest(),
    );
}

/// What the core will tell you about itself and the machine it is on.
fn register_introspection(reg: &mut Registry<Call>) {
    reg.register(
        MethodDef::new(
            "codec.list",
            Scope::Read,
            "Every codec and element in the catalogue, which of them this machine \
             actually has, and what it would pick.",
            handler(|call: Call, _| async move {
                // The whole answer is the catalogue's own listing: which
                // entries exist, which elements are present on this box, what
                // was selected and why. `gmx codec list` prints the same data.
                let mut value = body(godwinmix_core::catalogue::list())?;
                // What the programme is encoding with right now, which is not
                // always what a fresh selection would choose: an operator who
                // edited codecs.toml since startup needs to see both.
                if let Ok(status) = call.app.mixer.status().await {
                    if let Some(map) = value.as_object_mut() {
                        map.insert("running".into(), body(status.backend)?);
                    }
                }
                Ok(value)
            }),
        )
        .result(any_object)
        .tool(
            "list_codecs",
            Tier::Search,
            "Every codec in the catalogue with the GStreamer elements behind it, whether \
             this machine has them, and which one was picked for the programme. Use it \
             when a source or an output is slow and you want to know whether the box is \
             encoding in software.",
        ),
    );

    reg.register(
        MethodDef::new(
            "core.shutdown",
            Scope::Admin,
            "Stop the mixer, and with it the programme. Nothing else takes the show off \
             air, so this is deliberately its own call.",
            handler(|call: Call, _| async move {
                if call.dry_run {
                    return Ok(call.dry_run_answer(
                        true,
                        vec!["stop the programme and exit the process".into()],
                    ));
                }
                tracing::info!(trace_id = %call.trace_id, token = %call.token.id, "shutdown requested");
                call.app.quit.notify_one();
                Ok(json!({ "stopping": true }))
            }),
        )
        .destructive(),
    );
}

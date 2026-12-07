//! The sound pad: list, import, change and remove pads, and fire and stop
//! them. The pads live in `godwinmix_core::sfx::library`; a play is built in
//! the programme by the mixer only while it sounds.
//!
//! Reading the pad file, and the file itself, runs on a blocking worker.
//! The mixer loop only adds and removes an `appsrc`.

use super::{body, handler};
use crate::control::call::Call;
use godwinmix_core::sfx::{self, clip, library, SfxAnswer, SfxCall};
use godwinmix_protocol::error::{ErrorCode, RpcError};
use godwinmix_protocol::method::{schema_of, MethodDef, Registry, Tier};
use godwinmix_protocol::scope::Scope;
use godwinmix_protocol::sfx::*;
use serde_json::{json, Value};

#[path = "sfx_tools.rs"]
mod tools;

pub fn register(reg: &mut Registry<Call>) {
    tools::register(reg);
}

/// Run `f` on a blocking worker, its error a refusal that says where next.
async fn blocking<T: Send + 'static>(f: impl FnOnce() -> anyhow::Result<T> + Send + 'static) -> Result<T, RpcError> {
    tokio::task::spawn_blocking(f)
        .await
        .map_err(|e| RpcError::internal(format!("the sound pad worker stopped: {e}")))?
        .map_err(|e| RpcError::new(ErrorCode::InvalidParams, format!("{e:#}")).with("list", "sfx.list").with("formats", json!(SFX_FORMATS)))
}

/// One call on the mixer's plays.
async fn mixer(call: &Call, sfx: SfxCall) -> Result<SfxAnswer, RpcError> {
    call.app.mixer.sfx(sfx).await.map_err(|e| call.mixer_error(e))?.map_err(|m| RpcError::not_in_state(m).with("list", "sfx.list"))
}

async fn list(call: Call, _params: Value) -> Result<Value, RpcError> {
    let pads = blocking(|| library::list(&library::dir())).await?;
    let playing = mixer(&call, SfxCall::List).await?.playing;
    body(SfxList { pads, playing, formats: SFX_FORMATS.iter().map(|s| s.to_string()).collect() })
}

/// Read a file at the programme's format, which also checks it is sound.
async fn read(call: &Call, path: std::path::PathBuf) -> Result<std::sync::Arc<clip::Clip>, RpcError> {
    let caps = mixer(call, SfxCall::List).await?.caps.ok_or_else(|| RpcError::internal("the mixer did not say its audio format"))?;
    blocking(move || clip::load(&path, &caps)).await
}

async fn import(call: Call, params: Value) -> Result<Value, RpcError> {
    let req: SfxImportRequest = call.params(&params)?;
    let media = call.app.library.dir().to_path_buf();
    let asked = req.path.clone();
    let src = blocking(move || godwinmix_core::fx::import::locate(&media, &asked)).await?;
    let clip = read(&call, src.clone()).await?;
    let pad = blocking(move || {
        let dir = library::dir();
        let mut pad = library::import(&dir, &src, req)?;
        let ms = clip.duration.mseconds();
        library::set_duration(&dir, &pad.name, ms)?;
        pad.duration_ms = Some(ms);
        Ok(pad)
    })
    .await?;
    body(SfxPadReply { pad })
}

async fn set(call: Call, params: Value) -> Result<Value, RpcError> {
    let req: SfxSetRequest = call.params(&params)?;
    let pad = blocking(move || library::set(&library::dir(), req)).await?;
    body(SfxPadReply { pad })
}

async fn remove(call: Call, params: Value) -> Result<Value, RpcError> {
    let req: SfxNameRequest = call.params(&params)?;
    let name = req.name.clone();
    mixer(&call, SfxCall::Stop { name: Some(name.clone()), id: None }).await?;
    let pad = blocking(move || library::remove(&library::dir(), &name)).await?;
    body(SfxPadReply { pad })
}

async fn play(call: Call, params: Value) -> Result<Value, RpcError> {
    let req: SfxPlayRequest = call.params(&params)?;
    let name = req.name.clone();
    let pad = blocking(move || library::find(&library::dir(), &name)).await?;
    let clip = read(&call, library::file_of(&library::dir(), &pad)).await?;
    let gain = req.gain_db.unwrap_or(pad.gain_db).clamp(SFX_GAIN_RANGE.0, SFX_GAIN_RANGE.1);
    let bus = req.bus.or(pad.bus.clone()).filter(|b| !b.is_empty());
    let answer = mixer(&call, SfxCall::Play { pad: pad.name, bus, clip, volume: sfx::volume_of(gain) }).await?;
    body(answer.started)
}

async fn stop(call: Call, params: Value) -> Result<Value, RpcError> {
    let req: SfxStopRequest = call.params(&params)?;
    let answer = mixer(&call, SfxCall::Stop { name: req.name, id: req.id }).await?;
    body(SfxStopped { stopped: answer.stopped })
}

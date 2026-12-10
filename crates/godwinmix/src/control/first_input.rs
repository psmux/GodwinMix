//! `[scenes] auto_add_first_input`: a fresh studio shows its first input.
//!
//! When the option is on, the first source to go live is put into the first
//! scene, through `scene.item.add` like any other caller, so it lands in the
//! next free cell and the preview follows. Only while the studio is fresh:
//! the first scene is empty and no scene places a source. Once anything is
//! placed, by this or by a person, the watcher stops for good.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, OnceLock};

use crate::control::call::Call;
use crate::control::AppState;
use godwinmix_core::scene::{Collection, Content};
use godwinmix_core::snapshot::Tracker;
use godwinmix_core::state::{Event, SourceState};
use godwinmix_protocol::method::Registry;
use godwinmix_protocol::scope::{Scope, Token};
use serde_json::json;
use tokio::sync::broadcast;
use tracing::{info, warn};

static ON: AtomicBool = AtomicBool::new(false);

/// Set from the config before the control server starts.
pub fn configure(on: bool) {
    ON.store(on, Ordering::Relaxed);
}

/// What to do about a source that went live, given the scenes as they are.
#[derive(Debug, PartialEq)]
pub(crate) enum Next {
    /// Put it into the scene with this id.
    Place(String),
    /// The studio is no longer fresh: stop watching.
    Done,
    /// There is no scene yet: keep watching.
    Wait,
}

pub(crate) fn next(doc: &Collection) -> Next {
    let placed = doc.scenes.iter().flat_map(|s| s.items.iter()).any(|i| matches!(i.content, Content::Source { .. }));
    match doc.scenes.first() {
        None => Next::Wait,
        Some(first) if first.items.is_empty() && !placed => Next::Place(first.id.to_string()),
        Some(_) => Next::Done,
    }
}

pub fn spawn(app: AppState, snapshots: Arc<Tracker>) {
    if !ON.load(Ordering::Relaxed) {
        return;
    }
    tokio::spawn(async move {
        let mut events = app.mixer.subscribe();
        loop {
            match events.recv().await {
                Ok(envelope) => {
                    let Event::SourceStateChanged { source, state: SourceState::Live } = envelope.event else { continue };
                    match next(&app.scenes.document()) {
                        Next::Wait => continue,
                        Next::Done => return,
                        Next::Place(scene) => match add(&app, &snapshots, &scene, &source).await {
                            Ok(()) => {
                                info!(%source, %scene, "the first live input went into the first scene");
                                return;
                            }
                            Err(why) => warn!(%source, %scene, %why, "the first live input could not be put into the first scene"),
                        },
                    }
                }
                Err(broadcast::error::RecvError::Closed) => return,
                Err(broadcast::error::RecvError::Lagged(_)) => continue,
            }
        }
    });
}

fn registry() -> &'static Registry<Call> {
    static REG: OnceLock<Registry<Call>> = OnceLock::new();
    REG.get_or_init(crate::control::methods::registry)
}

async fn add(app: &AppState, snapshots: &Arc<Tracker>, scene: &str, source: &str) -> Result<(), String> {
    let def = registry().get("scene.item.add").ok_or("this core has no scene.item.add")?;
    let id = "first-input".to_string();
    let call = Call {
        app: app.clone(),
        snapshots: snapshots.clone(),
        token: Token { id: id.clone(), scopes: vec![Scope::Read, Scope::Operate], ..Token::open() },
        client: id,
        trace_id: "first-input".into(),
        dry_run: false,
        method: def.name,
    };
    (def.handler)(call, json!({ "scene": scene, "content": { "source": source } })).await.map(|_| ()).map_err(|e| e.message)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_fresh_studio_gets_its_first_input_placed() {
        let mut fresh = Collection::new("show", Default::default());
        fresh.scenes.clear();
        assert_eq!(next(&fresh), Next::Wait, "no scene yet");
        fresh.scenes.push(godwinmix_core::scene::Scene::new("Default scene"));
        let first = fresh.scenes[0].id.to_string();
        assert_eq!(next(&fresh), Next::Place(first));
        let mut used = fresh.clone();
        used.scenes[0].items.push(godwinmix_core::scene::Item::new(Content::Source { source: "cam".into() }));
        assert_eq!(next(&used), Next::Done, "something is placed already");
    }
}

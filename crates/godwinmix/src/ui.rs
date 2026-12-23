//! The reference web UI, and the files a plugin adds to it.
//!
//! The UI is a directory of plain ES modules, custom elements and CSS: no
//! framework, no build step, no npm. Every file is compiled into the binary as
//! a string behind the table below, so `godwinmix` stays one file you can copy
//! onto a machine. The whole set is about 230 kB uncompressed and there is not
//! one external request in it, which is what makes the page usable on a Pi and
//! over a phone's connection.
//!
//! Three things live here rather than in `control.rs`:
//!
//! * the static routes, one per file, so no request can ask for a path that is
//!   not in the table and directory traversal is impossible by construction;
//! * a real Content Security Policy, which is only worth setting because there
//!   is no inline script left in the page to need an exception;
//! * `/plugins/<name>/ui/*`, read from disk at request time, which is what the
//!   long unread `control.ui_dir` field was pointing at.

use axum::body::Body;
use axum::extract::Path as UrlPath;
use axum::http::{header, HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::Router;
use serde_json::json;
use std::path::{Component, PathBuf};
use std::sync::OnceLock;

/// Every file under `ui/`, except `ui/legacy/`, which has its own route.
///
/// Written out one by one rather than pulled in with a directory macro: the
/// list is the manifest, a reviewer can see exactly what ships, and a stray
/// file left in the tree does not silently become a public URL.
const ASSETS: &[(&str, &str)] = &[
    ("boot.js", include_str!("../../../ui/boot.js")),
    ("client/errors.js", include_str!("../../../ui/client/errors.js")),
    ("client/auth.js", include_str!("../../../ui/client/auth.js")),
    ("client/destinations.js", include_str!("../../../ui/client/destinations.js")),
    ("client/devices.js", include_str!("../../../ui/client/devices.js")),
    ("client/frames.js", include_str!("../../../ui/client/frames.js")),
    ("client/index.js", include_str!("../../../ui/client/index.js")),
    ("client/kind-params.js", include_str!("../../../ui/client/kind-params.js")),
    ("client/kinds.js", include_str!("../../../ui/client/kinds.js")),
    ("client/kind-look.js", include_str!("../../../ui/client/kind-look.js")),
    ("client/next-frame.js", include_str!("../../../ui/client/next-frame.js")),
    ("client/painters.js", include_str!("../../../ui/client/painters.js")),
    ("client/rpc.js", include_str!("../../../ui/client/rpc.js")),
    ("client/sandbox-client.js", include_str!("../../../ui/client/sandbox-client.js")),
    ("client/schema-form.js", include_str!("../../../ui/client/schema-form.js")),
    ("client/schema-notice.js", include_str!("../../../ui/client/schema-notice.js")),
    ("client/setup.js", include_str!("../../../ui/client/setup.js")),
    ("client/store.js", include_str!("../../../ui/client/store.js")),
    ("client/transport-legacy.js", include_str!("../../../ui/client/transport-legacy.js")),
    ("client/transport-rpc.js", include_str!("../../../ui/client/transport-rpc.js")),
    ("index.html", include_str!("../../../ui/index.html")),
    // Installing the page as an app: the manifest, the service worker, which
    // is served with this build's id written into it, and the page the worker
    // shows when the mixer cannot be reached.
    ("manifest.webmanifest", include_str!("../../../ui/manifest.webmanifest")),
    ("sw.js", include_str!("../../../ui/sw.js")),
    ("offline.html", include_str!("../../../ui/offline.html")),
    ("shell/install.js", include_str!("../../../ui/shell/install.js")),
    ("shell/trust.js", include_str!("../../../ui/shell/trust.js")),
    // The publisher: a browser's camera and microphone over WHIP. Alone at
    // /join/, and inside the page when Sources opens this browser's camera.
    ("join/index.html", include_str!("../../../ui/join/index.html")),
    ("join/join.css", include_str!("../../../ui/join/join.css")),
    ("join/page.js", include_str!("../../../ui/join/page.js")),
    ("join/publisher.js", include_str!("../../../ui/join/publisher.js")),
    ("join/form.js", include_str!("../../../ui/join/form.js")),
    ("join/cameras.js", include_str!("../../../ui/join/cameras.js")),
    ("join/cert-note.js", include_str!("../../../ui/join/cert-note.js")),
    ("join/devices.js", include_str!("../../../ui/join/devices.js")),
    ("join/session.js", include_str!("../../../ui/join/session.js")),
    ("join/retry.js", include_str!("../../../ui/join/retry.js")),
    ("join/tracks.js", include_str!("../../../ui/join/tracks.js")),
    ("join/whip.js", include_str!("../../../ui/join/whip.js")),
    ("join/meter.js", include_str!("../../../ui/join/meter.js")),
    ("join/stats.js", include_str!("../../../ui/join/stats.js")),
    ("join/name.js", include_str!("../../../ui/join/name.js")),
    ("join/name-field.js", include_str!("../../../ui/join/name-field.js")),
    ("join/wake.js", include_str!("../../../ui/join/wake.js")),
    ("join/flip.js", include_str!("../../../ui/join/flip.js")),
    // The programme alone, for a projector or a second monitor: the page at
    // /programme/ and the view it shares with the full screen button.
    ("programme/index.html", include_str!("../../../ui/programme/index.html")),
    ("programme/page.js", include_str!("../../../ui/programme/page.js")),
    ("panels/programme/view.js", include_str!("../../../ui/panels/programme/view.js")),
    ("panels/programme/fullscreen.js", include_str!("../../../ui/panels/programme/fullscreen.js")),
    ("panels/programme/displays.js", include_str!("../../../ui/panels/programme/displays.js")),
    ("panels/programme/programme.css", include_str!("../../../ui/panels/programme/programme.css")),
    // The teleprompter: alone at /prompter/ for a phone, a tablet or the
    // monitor under the glass, and the desk panel that writes and drives it.
    ("prompter/index.html", include_str!("../../../ui/prompter/index.html")),
    // A channel's watch page, alone at /watch/ for viewers.
    ("watch/index.html", include_str!("../../../ui/watch/index.html")),
    ("watch/watch.css", include_str!("../../../ui/watch/watch.css")),
    ("watch/page.js", include_str!("../../../ui/watch/page.js")),
    ("watch/links.js", include_str!("../../../ui/watch/links.js")),
    ("watch/ways.js", include_str!("../../../ui/watch/ways.js")),
    ("watch/clock.js", include_str!("../../../ui/watch/clock.js")),
    ("watch/play-hls.js", include_str!("../../../ui/watch/play-hls.js")),
    ("watch/play-webrtc.js", include_str!("../../../ui/watch/play-webrtc.js")),
    ("watch/play-fast.js", include_str!("../../../ui/watch/play-fast.js")),
    ("watch/fast-audio.js", include_str!("../../../ui/watch/fast-audio.js")),
    ("watch/bench.js", include_str!("../../../ui/watch/bench.js")),
    ("prompter/prompter.css", include_str!("../../../ui/prompter/prompter.css")),
    ("prompter/page.js", include_str!("../../../ui/prompter/page.js")),
    ("prompter/clock.js", include_str!("../../../ui/prompter/clock.js")),
    ("prompter/controls.js", include_str!("../../../ui/prompter/controls.js")),
    ("prompter/follow.js", include_str!("../../../ui/prompter/follow.js")),
    ("prompter/keys.js", include_str!("../../../ui/prompter/keys.js")),
    ("prompter/link.js", include_str!("../../../ui/prompter/link.js")),
    ("prompter/stage.js", include_str!("../../../ui/prompter/stage.js")),
    ("prompter/text.js", include_str!("../../../ui/prompter/text.js")),
    ("panels/prompter/entry.js", include_str!("../../../ui/panels/prompter/entry.js")),
    ("panels/prompter/panel.js", include_str!("../../../ui/panels/prompter/panel.js")),
    ("panels/prompter/editor.js", include_str!("../../../ui/panels/prompter/editor.js")),
    ("panels/prompter/drive.js", include_str!("../../../ui/panels/prompter/drive.js")),
    ("panels/prompter/share.js", include_str!("../../../ui/panels/prompter/share.js")),
    ("panels/prompter/prompter.css", include_str!("../../../ui/panels/prompter/prompter.css")),
    ("panels/camera/api.js", include_str!("../../../ui/panels/camera/api.js")),
    ("panels/camera/atem-card.js", include_str!("../../../ui/panels/camera/atem-card.js")),
    ("panels/camera/atem-chip.js", include_str!("../../../ui/panels/camera/atem-chip.js")),
    ("panels/camera/bus.js", include_str!("../../../ui/panels/camera/bus.js")),
    ("panels/camera/camera.css", include_str!("../../../ui/panels/camera/camera.css")),
    ("panels/camera/controls.js", include_str!("../../../ui/panels/camera/controls.js")),
    ("panels/camera/demo/atem.js", include_str!("../../../ui/panels/camera/demo/atem.js")),
    ("panels/camera/demo/client.js", include_str!("../../../ui/panels/camera/demo/client.js")),
    ("panels/camera/demo/paint.js", include_str!("../../../ui/panels/camera/demo/paint.js")),
    ("panels/camera/demo/ptz.js", include_str!("../../../ui/panels/camera/demo/ptz.js")),
    ("panels/camera/demo/rig.js", include_str!("../../../ui/panels/camera/demo/rig.js")),
    ("panels/camera/demo/tune.js", include_str!("../../../ui/panels/camera/demo/tune.js")),
    ("panels/camera/demo/tools.js", include_str!("../../../ui/panels/camera/demo/tools.js")),
    ("panels/camera/demo/view.js", include_str!("../../../ui/panels/camera/demo/view.js")),
    ("panels/camera/demo/world.js", include_str!("../../../ui/panels/camera/demo/world.js")),
    ("panels/camera/drive.js", include_str!("../../../ui/panels/camera/drive.js")),
    ("panels/camera/exposure.js", include_str!("../../../ui/panels/camera/exposure.js")),
    ("panels/camera/follow.js", include_str!("../../../ui/panels/camera/follow.js")),
    ("panels/camera/gamepad.js", include_str!("../../../ui/panels/camera/gamepad.js")),
    ("panels/camera/hub-read.js", include_str!("../../../ui/panels/camera/hub-read.js")),
    ("panels/camera/hub.js", include_str!("../../../ui/panels/camera/hub.js")),
    ("panels/camera/joystick.js", include_str!("../../../ui/panels/camera/joystick.js")),
    ("panels/camera/live.js", include_str!("../../../ui/panels/camera/live.js")),
    ("panels/camera/look.js", include_str!("../../../ui/panels/camera/look.js")),
    ("panels/camera/picture.js", include_str!("../../../ui/panels/camera/picture.js")),
    ("panels/camera/presets.js", include_str!("../../../ui/panels/camera/presets.js")),
    ("panels/camera/preview.js", include_str!("../../../ui/panels/camera/preview.js")),
    ("panels/camera/props-empty.js", include_str!("../../../ui/panels/camera/props-empty.js")),
    ("panels/camera/props.js", include_str!("../../../ui/panels/camera/props.js")),
    ("panels/camera/shapes.js", include_str!("../../../ui/panels/camera/shapes.js")),
    ("panels/camera/switcher-connect.js", include_str!("../../../ui/panels/camera/switcher-connect.js")),
    ("panels/camera/switcher-more.js", include_str!("../../../ui/panels/camera/switcher-more.js")),
    ("panels/camera/switcher.js", include_str!("../../../ui/panels/camera/switcher.js")),
    ("panels/camera/tiles.js", include_str!("../../../ui/panels/camera/tiles.js")),
    ("panels/camera/words.js", include_str!("../../../ui/panels/camera/words.js")),
    ("panels/camera/zoom.js", include_str!("../../../ui/panels/camera/zoom.js")),
    // Guests: the entry loads with the page, the rest when the panel is first shown.
    ("panels/guests/entry.js", include_str!("../../../ui/panels/guests/entry.js")),
    ("panels/guests/panel.js", include_str!("../../../ui/panels/guests/panel.js")),
    ("panels/guests/card.js", include_str!("../../../ui/panels/guests/card.js")),
    ("panels/guests/share.js", include_str!("../../../ui/panels/guests/share.js")),
    ("panels/guests/talk.js", include_str!("../../../ui/panels/guests/talk.js")),
    ("panels/guests/guests.css", include_str!("../../../ui/panels/guests/guests.css")),
    // Instant replay: the entry loads with the page, the panel when first
    // shown or when I, O or P is first pressed.
    ("panels/replay/entry.js", include_str!("../../../ui/panels/replay/entry.js")),
    ("panels/replay/panel.js", include_str!("../../../ui/panels/replay/panel.js")),
    ("panels/replay/setup.js", include_str!("../../../ui/panels/replay/setup.js")),
    ("panels/replay/angles.js", include_str!("../../../ui/panels/replay/angles.js")),
    ("panels/replay/events.js", include_str!("../../../ui/panels/replay/events.js")),
    ("panels/replay/controls.js", include_str!("../../../ui/panels/replay/controls.js")),
    ("panels/replay/replay.css", include_str!("../../../ui/panels/replay/replay.css")),
    ("join/shape.js", include_str!("../../../ui/join/shape.js")),
    ("join/shaper.js", include_str!("../../../ui/join/shaper.js")),
    ("join/shape-controls.js", include_str!("../../../ui/join/shape-controls.js")),
    ("join/wiring.js", include_str!("../../../ui/join/wiring.js")),
    ("join/return.js", include_str!("../../../ui/join/return.js")),
    ("kits/canvas/draw.js", include_str!("../../../ui/kits/canvas/draw.js")),
    ("kits/canvas/geometry.js", include_str!("../../../ui/kits/canvas/geometry.js")),
    ("kits/canvas/gizmos.js", include_str!("../../../ui/kits/canvas/gizmos.js")),
    ("kits/canvas/safe.js", include_str!("../../../ui/kits/canvas/safe.js")),
    ("kits/canvas/snap.js", include_str!("../../../ui/kits/canvas/snap.js")),
    ("kits/protocol/source-membership.js", include_str!("../../../ui/kits/protocol/source-membership.js")),
    ("kits/protocol/index.js", include_str!("../../../ui/kits/protocol/index.js")),
    ("kits/protocol/mirror.js", include_str!("../../../ui/kits/protocol/mirror.js")),
    ("kits/protocol/predict.js", include_str!("../../../ui/kits/protocol/predict.js")),
    ("kits/protocol/presence.js", include_str!("../../../ui/kits/protocol/presence.js")),
    ("kits/protocol/timing.js", include_str!("../../../ui/kits/protocol/timing.js")),
    ("kits/protocol/undo.js", include_str!("../../../ui/kits/protocol/undo.js")),
    ("kits/schema/describe.js", include_str!("../../../ui/kits/schema/describe.js")),
    ("kits/schema/index.js", include_str!("../../../ui/kits/schema/index.js")),
    ("kits/schema/registry.js", include_str!("../../../ui/kits/schema/registry.js")),
    ("kits/schema/render.js", include_str!("../../../ui/kits/schema/render.js")),
    ("kits/schema/ui-schema.js", include_str!("../../../ui/kits/schema/ui-schema.js")),
    ("panels/alerts/panel.js", include_str!("../../../ui/panels/alerts/panel.js")),
    ("panels/channels/art.js", include_str!("../../../ui/panels/channels/art.js")),
    ("panels/channels/brands.js", include_str!("../../../ui/panels/channels/brands.js")),
    ("panels/channels/bulk.js", include_str!("../../../ui/panels/channels/bulk.js")),
    ("panels/channels/sends.js", include_str!("../../../ui/panels/channels/sends.js")),
    ("panels/channels/card.js", include_str!("../../../ui/panels/channels/card.js")),
    ("panels/channels/channels.css", include_str!("../../../ui/panels/channels/channels.css")),
    ("panels/channels/connect-key.js", include_str!("../../../ui/panels/channels/connect-key.js")),
    ("panels/channels/connect.js", include_str!("../../../ui/panels/channels/connect.js")),
    ("panels/channels/create.js", include_str!("../../../ui/panels/channels/create.js")),
    ("panels/channels/destination-form.js", include_str!("../../../ui/panels/channels/destination-form.js")),
    ("panels/channels/distribute.js", include_str!("../../../ui/panels/channels/distribute.js")),
    ("panels/channels/to-programme.js", include_str!("../../../ui/panels/channels/to-programme.js")),
    ("panels/channels/edit.js", include_str!("../../../ui/panels/channels/edit.js")),
    ("panels/channels/entry.js", include_str!("../../../ui/panels/channels/entry.js")),
    ("panels/channels/fed-by.js", include_str!("../../../ui/panels/channels/fed-by.js")),
    ("panels/channels/feed.js", include_str!("../../../ui/panels/channels/feed.js")),
    ("panels/channels/fields.js", include_str!("../../../ui/panels/channels/fields.js")),
    ("panels/channels/go.js", include_str!("../../../ui/panels/channels/go.js")),
    ("panels/channels/install.js", include_str!("../../../ui/panels/channels/install.js")),
    ("panels/channels/keyed.js", include_str!("../../../ui/panels/channels/keyed.js")),
    ("panels/channels/keys.js", include_str!("../../../ui/panels/channels/keys.js")),
    ("panels/channels/livebox.js", include_str!("../../../ui/panels/channels/livebox.js")),
    ("panels/channels/livebox-parse.js", include_str!("../../../ui/panels/channels/livebox-parse.js")),
    ("panels/channels/layout.js", include_str!("../../../ui/panels/channels/layout.js")),
    ("panels/channels/local.js", include_str!("../../../ui/panels/channels/local.js")),
    ("panels/channels/watch-ways.js", include_str!("../../../ui/panels/channels/watch-ways.js")),
    ("panels/channels/model.js", include_str!("../../../ui/panels/channels/model.js")),
    ("panels/channels/paste.js", include_str!("../../../ui/panels/channels/paste.js")),
    ("panels/channels/paste-labels.js", include_str!("../../../ui/panels/channels/paste-labels.js")),
    ("panels/channels/panel.js", include_str!("../../../ui/panels/channels/panel.js")),
    ("panels/channels/picture.js", include_str!("../../../ui/panels/channels/picture.js")),
    ("panels/channels/plans.js", include_str!("../../../ui/panels/channels/plans.js")),
    ("panels/channels/protocols.js", include_str!("../../../ui/panels/channels/protocols.js")),
    ("panels/channels/qr-grid.js", include_str!("../../../ui/panels/channels/qr-grid.js")),
    ("panels/channels/qr.js", include_str!("../../../ui/panels/channels/qr.js")),
    ("panels/channels/reveal.js", include_str!("../../../ui/panels/channels/reveal.js")),
    ("panels/channels/rows.css", include_str!("../../../ui/panels/channels/rows.css")),
    ("panels/channels/rows.js", include_str!("../../../ui/panels/channels/rows.js")),
    ("panels/channels/rows-model.js", include_str!("../../../ui/panels/channels/rows-model.js")),
    ("panels/channels/streams.js", include_str!("../../../ui/panels/channels/streams.js")),
    ("panels/channels/watch.js", include_str!("../../../ui/panels/channels/watch.js")),
    ("panels/channels/viewer-links.js", include_str!("../../../ui/panels/channels/viewer-links.js")),
    ("panels/channels/ways.js", include_str!("../../../ui/panels/channels/ways.js")),
    ("panels/composer/canvas.js", include_str!("../../../ui/panels/composer/canvas.js")),
    ("panels/composer/catalogue.js", include_str!("../../../ui/panels/composer/catalogue.js")),
    ("panels/composer/composer.css", include_str!("../../../ui/panels/composer/composer.css")),
    ("panels/composer/composer.js", include_str!("../../../ui/panels/composer/composer.js")),
    ("panels/composer/inspector.js", include_str!("../../../ui/panels/composer/inspector.js")),
    ("panels/composer/cutout.js", include_str!("../../../ui/panels/composer/cutout.js")),
    ("panels/composer/lut.js", include_str!("../../../ui/panels/composer/lut.js")),
    ("panels/composer/lut.css", include_str!("../../../ui/panels/composer/lut.css")),
    ("panels/composer/colour.js", include_str!("../../../ui/panels/composer/colour.js")),
    ("panels/composer/key.js", include_str!("../../../ui/panels/composer/key.js")),
    ("panels/composer/ops.js", include_str!("../../../ui/panels/composer/ops.js")),
    ("panels/composer/others.js", include_str!("../../../ui/panels/composer/others.js")),
    ("panels/composer/motion.js", include_str!("../../../ui/panels/composer/motion.js")),
    ("panels/composer/tool-tabs.js", include_str!("../../../ui/panels/composer/tool-tabs.js")),
    // The Graphics gallery. Only entry.js loads with the page.
    ("panels/graphics/actions.js", include_str!("../../../ui/panels/graphics/actions.js")),
    ("panels/graphics/card.js", include_str!("../../../ui/panels/graphics/card.js")),
    ("panels/graphics/edit.js", include_str!("../../../ui/panels/graphics/edit.js")),
    ("panels/graphics/entry.js", include_str!("../../../ui/panels/graphics/entry.js")),
    ("panels/graphics/graphics.css", include_str!("../../../ui/panels/graphics/graphics.css")),
    ("panels/graphics/make.js", include_str!("../../../ui/panels/graphics/make.js")),
    ("panels/graphics/model.js", include_str!("../../../ui/panels/graphics/model.js")),
    ("panels/graphics/panel.js", include_str!("../../../ui/panels/graphics/panel.js")),
    ("panels/graphics/prompts.js", include_str!("../../../ui/panels/graphics/prompts.js")),
    ("panels/header/panel.js", include_str!("../../../ui/panels/header/panel.js")),
    ("panels/header/destinations.js", include_str!("../../../ui/panels/header/destinations.js")),
    ("panels/header/running-model.js", include_str!("../../../ui/panels/header/running-model.js")),
    ("panels/header/running-watch.js", include_str!("../../../ui/panels/header/running-watch.js")),
    ("panels/header/running.js", include_str!("../../../ui/panels/header/running.js")),
    ("panels/header/health.js", include_str!("../../../ui/panels/header/health.js")),
    ("panels/header/stop.js", include_str!("../../../ui/panels/header/stop.js")),
    ("panels/header/banner.js", include_str!("../../../ui/panels/header/banner.js")),
    ("panels/media/entry.js", include_str!("../../../ui/panels/media/entry.js")),
    ("panels/media/actions.js", include_str!("../../../ui/panels/media/actions.js")),
    ("panels/media/adbreak.js", include_str!("../../../ui/panels/media/adbreak.js")),
    ("panels/media/bar.js", include_str!("../../../ui/panels/media/bar.js")),
    ("panels/media/drag.js", include_str!("../../../ui/panels/media/drag.js")),
    ("panels/media/edit.js", include_str!("../../../ui/panels/media/edit.js")),
    ("panels/media/media.css", include_str!("../../../ui/panels/media/media.css")),
    ("panels/media/menus.js", include_str!("../../../ui/panels/media/menus.js")),
    ("panels/media/model.js", include_str!("../../../ui/panels/media/model.js")),
    ("panels/media/panel.js", include_str!("../../../ui/panels/media/panel.js")),
    ("panels/media/rail.js", include_str!("../../../ui/panels/media/rail.js")),
    ("panels/media/row.js", include_str!("../../../ui/panels/media/row.js")),
    ("panels/media/upload.js", include_str!("../../../ui/panels/media/upload.js")),
    ("panels/multiview/panel.js", include_str!("../../../ui/panels/multiview/panel.js")),
    ("panels/multiview/wanted.js", include_str!("../../../ui/panels/multiview/wanted.js")),
    ("panels/multiview/backup-banner.js", include_str!("../../../ui/panels/multiview/backup-banner.js")),
    ("panels/multiview/studio.js", include_str!("../../../ui/panels/multiview/studio.js")),
    ("panels/multiview/transition-default.js", include_str!("../../../ui/panels/multiview/transition-default.js")),
    ("panels/multiview/transition-picker.js", include_str!("../../../ui/panels/multiview/transition-picker.js")),
    ("panels/multiview/transition-lengths.js", include_str!("../../../ui/panels/multiview/transition-lengths.js")),
    ("panels/multiview/bank-extras.js", include_str!("../../../ui/panels/multiview/bank-extras.js")),
    ("panels/multiview/fx-gallery.js", include_str!("../../../ui/panels/multiview/fx-gallery.js")),
    ("panels/multiview/studio.css", include_str!("../../../ui/panels/multiview/studio.css")),
    ("panels/multiview/studio-armed.js", include_str!("../../../ui/panels/multiview/studio-armed.js")),
    ("panels/multiview/studio-camera.js", include_str!("../../../ui/panels/multiview/studio-camera.js")),
    ("panels/multiview/studio-picture.js", include_str!("../../../ui/panels/multiview/studio-picture.js")),
    ("panels/multiview/monitor-rate.js", include_str!("../../../ui/panels/multiview/monitor-rate.js")),
    ("panels/multiview/programme-picture.js", include_str!("../../../ui/panels/multiview/programme-picture.js")),
    ("panels/multiview/programme-meter.js", include_str!("../../../ui/panels/multiview/programme-meter.js")),
    ("panels/multiview/studio-next.js", include_str!("../../../ui/panels/multiview/studio-next.js")),
    ("panels/multiview/studio-slots.js", include_str!("../../../ui/panels/multiview/studio-slots.js")),
    ("panels/multiview/studio-popover.js", include_str!("../../../ui/panels/multiview/studio-popover.js")),
    ("panels/multiview/transition-state.js", include_str!("../../../ui/panels/multiview/transition-state.js")),
    ("panels/multiview/transition-icons.js", include_str!("../../../ui/panels/multiview/transition-icons.js")),
    ("panels/multiview/transition-sheet.js", include_str!("../../../ui/panels/multiview/transition-sheet.js")),
    ("panels/outputs/destination.js", include_str!("../../../ui/panels/outputs/destination.js")),
    ("panels/outputs/failure.js", include_str!("../../../ui/panels/outputs/failure.js")),
    ("panels/outputs/out-meta.js", include_str!("../../../ui/panels/outputs/out-meta.js")),
    ("panels/audio/panel.js", include_str!("../../../ui/panels/audio/panel.js")),
    ("panels/audio/chain.js", include_str!("../../../ui/panels/audio/chain.js")),
    ("panels/audio/chain.css", include_str!("../../../ui/panels/audio/chain.css")),
    ("panels/audio/desk.js", include_str!("../../../ui/panels/audio/desk.js")),
    ("panels/audio/desk.css", include_str!("../../../ui/panels/audio/desk.css")),
    ("panels/audio/pads.js", include_str!("../../../ui/panels/audio/pads.js")),
    ("panels/audio/bus-strip.js", include_str!("../../../ui/panels/audio/bus-strip.js")),
    ("panels/audio/level.js", include_str!("../../../ui/panels/audio/level.js")),
    ("panels/audio/listen.js", include_str!("../../../ui/panels/audio/listen.js")),
    ("panels/outputs/recording.js", include_str!("../../../ui/panels/outputs/recording.js")),
    ("panels/outputs/record-start.js", include_str!("../../../ui/panels/outputs/record-start.js")),
    ("panels/outputs/record-stop.js", include_str!("../../../ui/panels/outputs/record-stop.js")),
    ("panels/outputs/stream-toggle.js", include_str!("../../../ui/panels/outputs/stream-toggle.js")),
    ("panels/outputs/panel.js", include_str!("../../../ui/panels/outputs/panel.js")),
    ("panels/outputs/views.js", include_str!("../../../ui/panels/outputs/views.js")),
("panels/renditions/bars.js", include_str!("../../../ui/panels/renditions/bars.js")),
    ("panels/plugins/act.js", include_str!("../../../ui/panels/plugins/act.js")),
    ("panels/plugins/card.js", include_str!("../../../ui/panels/plugins/card.js")),
    ("panels/plugins/detail.js", include_str!("../../../ui/panels/plugins/detail.js")),
    ("panels/plugins/install.js", include_str!("../../../ui/panels/plugins/install.js")),
    ("panels/plugins/media.js", include_str!("../../../ui/panels/plugins/media.js")),
    ("panels/plugins/model.js", include_str!("../../../ui/panels/plugins/model.js")),
    ("panels/plugins/plugins.css", include_str!("../../../ui/panels/plugins/plugins.css")),
    ("panels/plugins/ready.js", include_str!("../../../ui/panels/plugins/ready.js")),
    ("panels/plugins/rows.js", include_str!("../../../ui/panels/plugins/rows.js")),
    ("panels/plugins/store.css", include_str!("../../../ui/panels/plugins/store.css")),
    ("panels/plugins/store.js", include_str!("../../../ui/panels/plugins/store.js")),
    ("panels/plugins/view.js", include_str!("../../../ui/panels/plugins/view.js")),
    ("panels/routing/act.js", include_str!("../../../ui/panels/routing/act.js")),
    ("panels/routing/data.js", include_str!("../../../ui/panels/routing/data.js")),
    ("panels/routing/grid.js", include_str!("../../../ui/panels/routing/grid.js")),
    ("panels/routing/link.js", include_str!("../../../ui/panels/routing/link.js")),
    ("panels/routing/list.js", include_str!("../../../ui/panels/routing/list.js")),
    ("panels/routing/model.js", include_str!("../../../ui/panels/routing/model.js")),
    ("panels/routing/routing.css", include_str!("../../../ui/panels/routing/routing.css")),
    ("panels/routing/view.js", include_str!("../../../ui/panels/routing/view.js")),
    ("panels/headend/act.js", include_str!("../../../ui/panels/headend/act.js")),
    ("panels/headend/band.js", include_str!("../../../ui/panels/headend/band.js")),
    ("panels/headend/channel-parts.js", include_str!("../../../ui/panels/headend/channel-parts.js")),
    ("panels/headend/channels.js", include_str!("../../../ui/panels/headend/channels.js")),
    ("panels/headend/charts.js", include_str!("../../../ui/panels/headend/charts.js")),
    ("panels/headend/conv.js", include_str!("../../../ui/panels/headend/conv.js")),
    ("panels/headend/conv-fields.js", include_str!("../../../ui/panels/headend/conv-fields.js")),
    ("panels/headend/custom-form.js", include_str!("../../../ui/panels/headend/custom-form.js")),
    ("panels/headend/data.js", include_str!("../../../ui/panels/headend/data.js")),
    ("panels/headend/drawer.js", include_str!("../../../ui/panels/headend/drawer.js")),
    ("panels/headend/editor.js", include_str!("../../../ui/panels/headend/editor.js")),
    ("panels/headend/form.js", include_str!("../../../ui/panels/headend/form.js")),
    ("panels/headend/gpu.js", include_str!("../../../ui/panels/headend/gpu.js")),
    ("panels/headend/grid.js", include_str!("../../../ui/panels/headend/grid.js")),
    ("panels/headend/groups.js", include_str!("../../../ui/panels/headend/groups.js")),
    ("panels/headend/headend.css", include_str!("../../../ui/panels/headend/headend.css")),
    ("panels/headend/import-report.js", include_str!("../../../ui/panels/headend/import-report.js")),
    ("panels/headend/import.js", include_str!("../../../ui/panels/headend/import.js")),
    ("panels/headend/ladder-box.js", include_str!("../../../ui/panels/headend/ladder-box.js")),
    ("panels/headend/machine.js", include_str!("../../../ui/panels/headend/machine.js")),
    ("panels/headend/model.js", include_str!("../../../ui/panels/headend/model.js")),
    ("panels/headend/overrides.js", include_str!("../../../ui/panels/headend/overrides.js")),
    ("panels/headend/parts.js", include_str!("../../../ui/panels/headend/parts.js")),
    ("panels/headend/picture.js", include_str!("../../../ui/panels/headend/picture.js")),
    ("panels/headend/player.js", include_str!("../../../ui/panels/headend/player.js")),
    ("panels/headend/profiles.js", include_str!("../../../ui/panels/headend/profiles.js")),
    ("panels/headend/scan.js", include_str!("../../../ui/panels/headend/scan.js")),
    ("panels/headend/setup.css", include_str!("../../../ui/panels/headend/setup.css")),
    ("panels/headend/setup.js", include_str!("../../../ui/panels/headend/setup.js")),
    ("panels/headend/sheet.js", include_str!("../../../ui/panels/headend/sheet.js")),
    ("panels/headend/station.js", include_str!("../../../ui/panels/headend/station.js")),
    ("panels/headend/tile.js", include_str!("../../../ui/panels/headend/tile.js")),
    ("panels/headend/tiles.css", include_str!("../../../ui/panels/headend/tiles.css")),
    ("panels/headend/tools.js", include_str!("../../../ui/panels/headend/tools.js")),
    ("panels/headend/totals.js", include_str!("../../../ui/panels/headend/totals.js")),
    ("panels/headend/view.js", include_str!("../../../ui/panels/headend/view.js")),
    ("panels/flowmap/act.js", include_str!("../../../ui/panels/flowmap/act.js")),
    ("panels/flowmap/data.js", include_str!("../../../ui/panels/flowmap/data.js")),
    ("panels/flowmap/dots.js", include_str!("../../../ui/panels/flowmap/dots.js")),
    ("panels/flowmap/flowmap.css", include_str!("../../../ui/panels/flowmap/flowmap.css")),
    ("panels/flowmap/frame.js", include_str!("../../../ui/panels/flowmap/frame.js")),
    ("panels/flowmap/geom.js", include_str!("../../../ui/panels/flowmap/geom.js")),
    ("panels/flowmap/graph-direct.js", include_str!("../../../ui/panels/flowmap/graph-direct.js")),
    ("panels/flowmap/graph-mixed.js", include_str!("../../../ui/panels/flowmap/graph-mixed.js")),
    ("panels/flowmap/graph.js", include_str!("../../../ui/panels/flowmap/graph.js")),
    ("panels/flowmap/layout.js", include_str!("../../../ui/panels/flowmap/layout.js")),
    ("panels/flowmap/map.js", include_str!("../../../ui/panels/flowmap/map.js")),
    ("panels/flowmap/mixed.js", include_str!("../../../ui/panels/flowmap/mixed.js")),
    ("panels/flowmap/paint.js", include_str!("../../../ui/panels/flowmap/paint.js")),
    ("panels/flowmap/path.js", include_str!("../../../ui/panels/flowmap/path.js")),
    ("panels/flowmap/pointer.js", include_str!("../../../ui/panels/flowmap/pointer.js")),
    ("panels/flowmap/tip-parts.js", include_str!("../../../ui/panels/flowmap/tip-parts.js")),
    ("panels/flowmap/tip.js", include_str!("../../../ui/panels/flowmap/tip.js")),
    ("panels/flowmap/tone.js", include_str!("../../../ui/panels/flowmap/tone.js")),
    ("panels/flowmap/tools.js", include_str!("../../../ui/panels/flowmap/tools.js")),
    ("panels/flowmap/view.js", include_str!("../../../ui/panels/flowmap/view.js")),
    ("panels/flowmap/words.js", include_str!("../../../ui/panels/flowmap/words.js")),
    // hls.js 1.6.15, light build, Apache-2.0 (ui/vendor/hls.js-LICENSE.txt): the
    // headend drawer's player where a browser cannot play HLS itself, added
    // by a <script> the first time a drawer opens a player.
    ("vendor/hls.light.min.js", include_str!("../../../ui/vendor/hls.light.min.js")),
    ("panels/wall/act.js", include_str!("../../../ui/panels/wall/act.js")),
    ("panels/wall/bulk-parse.js", include_str!("../../../ui/panels/wall/bulk-parse.js")),
    ("panels/wall/bulk-table.js", include_str!("../../../ui/panels/wall/bulk-table.js")),
    ("panels/wall/bulk.js", include_str!("../../../ui/panels/wall/bulk.js")),
    ("panels/wall/cells.js", include_str!("../../../ui/panels/wall/cells.js")),
    ("panels/wall/channel-data.js", include_str!("../../../ui/panels/wall/channel-data.js")),
    ("panels/wall/channel-model.js", include_str!("../../../ui/panels/wall/channel-model.js")),
    ("panels/wall/channel-rows.js", include_str!("../../../ui/panels/wall/channel-rows.js")),
    ("panels/wall/data.js", include_str!("../../../ui/panels/wall/data.js")),
    ("panels/wall/detail-hls.js", include_str!("../../../ui/panels/wall/detail-hls.js")),
    ("panels/wall/detail-outputs.js", include_str!("../../../ui/panels/wall/detail-outputs.js")),
    ("panels/wall/detail.js", include_str!("../../../ui/panels/wall/detail.js")),
    ("panels/wall/dialogs.css", include_str!("../../../ui/panels/wall/dialogs.css")),
    ("panels/wall/model.js", include_str!("../../../ui/panels/wall/model.js")),
    ("panels/wall/rows.js", include_str!("../../../ui/panels/wall/rows.js")),
    ("panels/wall/sheet.js", include_str!("../../../ui/panels/wall/sheet.js")),
    ("panels/wall/task.js", include_str!("../../../ui/panels/wall/task.js")),
    ("panels/wall/thumbs.js", include_str!("../../../ui/panels/wall/thumbs.js")),
    ("panels/wall/top.js", include_str!("../../../ui/panels/wall/top.js")),
    ("panels/wall/view.js", include_str!("../../../ui/panels/wall/view.js")),
    ("panels/wall/virtual.js", include_str!("../../../ui/panels/wall/virtual.js")),
    ("panels/wall/wall.css", include_str!("../../../ui/panels/wall/wall.css")),
    ("panels/renditions/custom.js", include_str!("../../../ui/panels/renditions/custom.js")),
    ("panels/renditions/custom-advanced.js", include_str!("../../../ui/panels/renditions/custom-advanced.js")),
    ("panels/renditions/format-step.js", include_str!("../../../ui/panels/renditions/format-step.js")),
    ("panels/renditions/hls-add.js", include_str!("../../../ui/panels/renditions/hls-add.js")),
    ("panels/renditions/hls-card.js", include_str!("../../../ui/panels/renditions/hls-card.js")),
    ("panels/renditions/hls-settings.js", include_str!("../../../ui/panels/renditions/hls-settings.js")),
    ("panels/renditions/ladder.js", include_str!("../../../ui/panels/renditions/ladder.js")),
    ("panels/renditions/model.js", include_str!("../../../ui/panels/renditions/model.js")),
    ("panels/renditions/plan-feed.js", include_str!("../../../ui/panels/renditions/plan-feed.js")),
    ("panels/renditions/refusal.js", include_str!("../../../ui/panels/renditions/refusal.js")),
    ("panels/renditions/renditions.css", include_str!("../../../ui/panels/renditions/renditions.css")),
    ("panels/renditions/resources.js", include_str!("../../../ui/panels/renditions/resources.js")),
    ("panels/renditions/rung-advanced.js", include_str!("../../../ui/panels/renditions/rung-advanced.js")),
    ("panels/renditions/shared.js", include_str!("../../../ui/panels/renditions/shared.js")),
    ("panels/renditions/usage.js", include_str!("../../../ui/panels/renditions/usage.js")),
    ("panels/renditions/words.js", include_str!("../../../ui/panels/renditions/words.js")),
    ("panels/scenes/more.js", include_str!("../../../ui/panels/scenes/more.js")),
    ("panels/scenes/fix.js", include_str!("../../../ui/panels/scenes/fix.js")),
    ("panels/scenes/fix-row.js", include_str!("../../../ui/panels/scenes/fix-row.js")),
    ("panels/scenes/fix-note.js", include_str!("../../../ui/panels/scenes/fix-note.js")),
    ("panels/scenes/green-screen.js", include_str!("../../../ui/panels/scenes/green-screen.js")),
    ("panels/scenes/green-screen-tiles.js", include_str!("../../../ui/panels/scenes/green-screen-tiles.js")),
    ("panels/scenes/green-screen.css", include_str!("../../../ui/panels/scenes/green-screen.css")),
    ("panels/scenes/fix.css", include_str!("../../../ui/panels/scenes/fix.css")),
    ("panels/scenes/marks.js", include_str!("../../../ui/panels/scenes/marks.js")),
    ("panels/scenes/pictures.js", include_str!("../../../ui/panels/scenes/pictures.js")),
    ("panels/scenes/pictures.css", include_str!("../../../ui/panels/scenes/pictures.css")),
    ("panels/scenes/draw.js", include_str!("../../../ui/panels/scenes/draw.js")),
    ("panels/scenes/panel.js", include_str!("../../../ui/panels/scenes/panel.js")),
    ("panels/sources/browser-channel.js", include_str!("../../../ui/panels/sources/browser-channel.js")),
    ("panels/sources/browser-device.js", include_str!("../../../ui/panels/sources/browser-device.js")),
    ("panels/sources/browser-dock.js", include_str!("../../../ui/panels/sources/browser-dock.js")),
    ("panels/sources/browser-entry.js", include_str!("../../../ui/panels/sources/browser-entry.js")),
    ("panels/sources/phone-camera.js", include_str!("../../../ui/panels/sources/phone-camera.js")),
    ("panels/sources/first-air.js", include_str!("../../../ui/panels/sources/first-air.js")),
    ("panels/sources/item-look.js", include_str!("../../../ui/panels/sources/item-look.js")),
    ("panels/sources/local.js", include_str!("../../../ui/panels/sources/local.js")),
    ("panels/sources/chooser-loader.js", include_str!("../../../ui/panels/sources/chooser-loader.js")),
    ("panels/sources/chooser.js", include_str!("../../../ui/panels/sources/chooser.js")),
    ("panels/sources/drawer.js", include_str!("../../../ui/panels/sources/drawer.js")),
    ("panels/sources/chooser-preview.js", include_str!("../../../ui/panels/sources/chooser-preview.js")),
    ("panels/sources/panel.js", include_str!("../../../ui/panels/sources/panel.js")),
    ("panels/sources/clip-end.js", include_str!("../../../ui/panels/sources/clip-end.js")),
    ("panels/sources/scene-strip.js", include_str!("../../../ui/panels/sources/scene-strip.js")),
    ("panels/sources/setreq.js", include_str!("../../../ui/panels/sources/setreq.js")),
    ("panels/sources/tile.js", include_str!("../../../ui/panels/sources/tile.js")),
    ("panels/sources/tile-strip.js", include_str!("../../../ui/panels/sources/tile-strip.js")),
    ("panels/sources/tile-level.js", include_str!("../../../ui/panels/sources/tile-level.js")),
    // A source's backup: its line on the tile and the programme, which loads
    // when a source first has something to say, and the section in its
    // settings, which loads with the drawer.
    ("panels/sources/backup-slot.js", include_str!("../../../ui/panels/sources/backup-slot.js")),
    ("panels/sources/backup.css", include_str!("../../../ui/panels/sources/backup.css")),
    ("panels/sources/backup-status.js", include_str!("../../../ui/panels/sources/backup-status.js")),
    ("panels/sources/backup-line.js", include_str!("../../../ui/panels/sources/backup-line.js")),
    ("panels/sources/backup-rule.js", include_str!("../../../ui/panels/sources/backup-rule.js")),
    ("panels/sources/backup-form.js", include_str!("../../../ui/panels/sources/backup-form.js")),
    ("panels/sources/text-presets.js", include_str!("../../../ui/panels/sources/text-presets.js")),
    ("panels/sources/text-fields.js", include_str!("../../../ui/panels/sources/text-fields.js")),
    ("panels/sources/text-editor.js", include_str!("../../../ui/panels/sources/text-editor.js")),
    // Interact: a web page source used by hand, fetched on its first use.
    ("panels/sources/page-interact.js", include_str!("../../../ui/panels/sources/page-interact.js")),
    ("panels/sources/page-geometry.js", include_str!("../../../ui/panels/sources/page-geometry.js")),
    ("panels/sources/page.css", include_str!("../../../ui/panels/sources/page.css")),
    // Live data: the feeds and their bindings, opened from Sources or a text's editor.
    ("panels/data/dialog.js", include_str!("../../../ui/panels/data/dialog.js")),
    ("panels/data/feed-list.js", include_str!("../../../ui/panels/data/feed-list.js")),
    ("panels/data/tester.js", include_str!("../../../ui/panels/data/tester.js")),
    ("panels/data/model.js", include_str!("../../../ui/panels/data/model.js")),
    ("panels/sources/graphic-fields.js", include_str!("../../../ui/panels/sources/graphic-fields.js")),
    ("panels/sources/graphic-pick.js", include_str!("../../../ui/panels/sources/graphic-pick.js")),
    ("panels/sources/graphic-editor.js", include_str!("../../../ui/panels/sources/graphic-editor.js")),
    ("panels/welcome/after.js", include_str!("../../../ui/panels/welcome/after.js")),
    ("panels/welcome/install.js", include_str!("../../../ui/panels/welcome/install.js")),
    ("panels/welcome/checklist.js", include_str!("../../../ui/panels/welcome/checklist.js")),
    ("panels/welcome/obs-import.js", include_str!("../../../ui/panels/welcome/obs-import.js")),
    ("panels/welcome/defaults.js", include_str!("../../../ui/panels/welcome/defaults.js")),
    ("panels/welcome/panel.js", include_str!("../../../ui/panels/welcome/panel.js")),
    ("panels/welcome/tiles.js", include_str!("../../../ui/panels/welcome/tiles.js")),
    ("shell/commands.js", include_str!("../../../ui/shell/commands.js")),
    ("shell/dom.js", include_str!("../../../ui/shell/dom.js")),
    ("shell/error-actions.js", include_str!("../../../ui/shell/error-actions.js")),
    ("shell/focus.js", include_str!("../../../ui/shell/focus.js")),
    ("shell/fader.js", include_str!("../../../ui/shell/fader.js")),
    ("shell/firstrun.js", include_str!("../../../ui/shell/firstrun.js")),
    ("shell/float-drag.js", include_str!("../../../ui/shell/float-drag.js")),
    ("shell/keymap.js", include_str!("../../../ui/shell/keymap.js")),
    ("shell/layout.js", include_str!("../../../ui/shell/layout.js")),
    ("panels/sources/workspace.js", include_str!("../../../ui/panels/sources/workspace.js")),
    ("shell/dock-presets.js", include_str!("../../../ui/shell/dock-presets.js")),
    ("shell/dock-geometry.js", include_str!("../../../ui/shell/dock-geometry.js")),
    ("shell/dock.js", include_str!("../../../ui/shell/dock.js")),
    ("shell/dock-model.js", include_str!("../../../ui/shell/dock-model.js")),
    ("shell/dock-pointer.js", include_str!("../../../ui/shell/dock-pointer.js")),
    ("shell/dock-menu.js", include_str!("../../../ui/shell/dock-menu.js")),
    ("shell/dock-view.js", include_str!("../../../ui/shell/dock-view.js")),
    ("shell/phone-mode.js", include_str!("../../../ui/shell/phone-mode.js")),
    ("shell/phone.js", include_str!("../../../ui/shell/phone.js")),
    ("shell/phone-icons.js", include_str!("../../../ui/shell/phone-icons.js")),
    ("shell/phone-more.js", include_str!("../../../ui/shell/phone-more.js")),
    ("shell/menu.js", include_str!("../../../ui/shell/menu.js")),
    ("shell/menubar.js", include_str!("../../../ui/shell/menubar.js")),
    ("shell/menus.js", include_str!("../../../ui/shell/menus.js")),
    // The menu bar's contents, for the page and for the desktop app's native
    // menu. Data, fetched when a menu first opens.
    ("shell/menus.json", include_str!("../../../ui/shell/menus.json")),
    ("shell/agents.js", include_str!("../../../ui/shell/agents.js")),
    ("shell/signin.js", include_str!("../../../ui/shell/signin.js")),
    ("shell/signin-page.js", include_str!("../../../ui/shell/signin-page.js")),
    ("shell/password.js", include_str!("../../../ui/shell/password.js")),
    ("shell/users-card.js", include_str!("../../../ui/shell/users-card.js")),
    ("shell/users-rows.js", include_str!("../../../ui/shell/users-rows.js")),
    ("shell/agents-setup.js", include_str!("../../../ui/shell/agents-setup.js")),
    ("shell/agents-manual.js", include_str!("../../../ui/shell/agents-manual.js")),
    ("shell/devices.js", include_str!("../../../ui/shell/devices.js")),
    ("shell/devices-list.js", include_str!("../../../ui/shell/devices-list.js")),
    ("shell/devices-share.js", include_str!("../../../ui/shell/devices-share.js")),
    ("shell/menu-actions.js", include_str!("../../../ui/shell/menu-actions.js")),
    ("shell/project.js", include_str!("../../../ui/shell/project.js")),
    ("shell/project-open.js", include_str!("../../../ui/shell/project-open.js")),
    ("shell/mixer-config.js", include_str!("../../../ui/shell/mixer-config.js")),
    ("shell/mixer-fields.js", include_str!("../../../ui/shell/mixer-fields.js")),
    ("shell/mixer-form.js", include_str!("../../../ui/shell/mixer-form.js")),
    ("shell/mixer-settings.js", include_str!("../../../ui/shell/mixer-settings.js")),
    ("shell/custom-style.js", include_str!("../../../ui/shell/custom-style.js")),
    ("shell/folder-picker.js", include_str!("../../../ui/shell/folder-picker.js")),
    ("shell/meter.js", include_str!("../../../ui/shell/meter.js")),
    ("shell/meter-hold.js", include_str!("../../../ui/shell/meter-hold.js")),
    ("shell/modal.js", include_str!("../../../ui/shell/modal.js")),
    ("shell/scene-health.js", include_str!("../../../ui/shell/scene-health.js")),
    ("shell/palette.js", include_str!("../../../ui/shell/palette.js")),
    ("shell/lazy-action.js", include_str!("../../../ui/shell/lazy-action.js")),
    ("shell/lazy-panel.js", include_str!("../../../ui/shell/lazy-panel.js")),
    ("shell/restart-bar.js", include_str!("../../../ui/shell/restart-bar.js")),
    ("shell/restart-check.js", include_str!("../../../ui/shell/restart-check.js")),
    ("shell/cutout-ready.js", include_str!("../../../ui/shell/cutout-ready.js")),
    ("shell/after-take.js", include_str!("../../../ui/shell/after-take.js")),
    ("shell/scene-session.js", include_str!("../../../ui/shell/scene-session.js")),
    ("shell/source-files.js", include_str!("../../../ui/shell/source-files.js")),
    ("shell/picker-loader.js", include_str!("../../../ui/shell/picker-loader.js")),
    ("shell/picker.js", include_str!("../../../ui/shell/picker.js")),
    ("shell/picker-setup.js", include_str!("../../../ui/shell/picker-setup.js")),
    ("shell/setup-note.js", include_str!("../../../ui/shell/setup-note.js")),
    ("shell/pointer.js", include_str!("../../../ui/shell/pointer.js")),
    ("shell/touch.js", include_str!("../../../ui/shell/touch.js")),
    ("shell/conflicts.js", include_str!("../../../ui/shell/conflicts.js")),
    ("shell/presence.js", include_str!("../../../ui/shell/presence.js")),
    ("shell/registry.js", include_str!("../../../ui/shell/registry.js")),
    ("shell/sandbox.js", include_str!("../../../ui/shell/sandbox.js")),
    ("shell/selection.js", include_str!("../../../ui/shell/selection.js")),
    ("shell/settings.js", include_str!("../../../ui/shell/settings.js")),
    ("shell/show-tabs.js", include_str!("../../../ui/shell/show-tabs.js")),
    ("shell/show-actions.js", include_str!("../../../ui/shell/show-actions.js")),
    ("shell/direct-page.js", include_str!("../../../ui/shell/direct-page.js")),
    ("shell/show-file.js", include_str!("../../../ui/shell/show-file.js")),
    ("shell/show-remove.js", include_str!("../../../ui/shell/show-remove.js")),
    ("shell/show-close.js", include_str!("../../../ui/shell/show-close.js")),
    ("shell/show-rename.js", include_str!("../../../ui/shell/show-rename.js")),
    ("shell/shows.css", include_str!("../../../ui/shell/shows.css")),
    ("shell/settings-dialog.js", include_str!("../../../ui/shell/settings-dialog.js")),
    ("shell/shell.js", include_str!("../../../ui/shell/shell.js")),
    ("shell/theme.js", include_str!("../../../ui/shell/theme.js")),
    ("shell/toast.js", include_str!("../../../ui/shell/toast.js")),
    ("shell/undo.js", include_str!("../../../ui/shell/undo.js")),
    ("themes/base.css", include_str!("../../../ui/themes/base.css")),
    ("themes/dock.css", include_str!("../../../ui/themes/dock.css")),
    ("themes/touch.css", include_str!("../../../ui/themes/touch.css")),
    ("themes/phone.css", include_str!("../../../ui/themes/phone.css")),
    ("themes/premium.css", include_str!("../../../ui/themes/premium.css")),
    ("themes/dark.css", include_str!("../../../ui/themes/dark.css")),
    ("themes/high-contrast.css", include_str!("../../../ui/themes/high-contrast.css")),
    ("themes/light.css", include_str!("../../../ui/themes/light.css")),
    ("themes/system.css", include_str!("../../../ui/themes/system.css")),
];

/// The pictures: the app icons the manifest and `index.html` name. Bytes, not
/// text, so they have a table of their own.
const IMAGES: &[(&str, &[u8])] = &[
    ("icons/icon-192.png", include_bytes!("../../../ui/icons/icon-192.png")),
    ("icons/icon-512.png", include_bytes!("../../../ui/icons/icon-512.png")),
    ("icons/maskable-512.png", include_bytes!("../../../ui/icons/maskable-512.png")),
    ("icons/apple-touch-icon.png", include_bytes!("../../../ui/icons/apple-touch-icon.png")),
    // Inter, the Studio theme's one typeface, Latin and Latin Extended, under
    // the SIL Open Font License beside it in ui/fonts.
    ("fonts/inter-latin.woff2", include_bytes!("../../../ui/fonts/inter-latin.woff2")),
    ("fonts/inter-latin-ext.woff2", include_bytes!("../../../ui/fonts/inter-latin-ext.woff2")),
];

/// What the service worker's `BUILD` is replaced with: the version and a hash
/// of every file served, so any change to the page is a new worker, and a new
/// worker drops the old build's cache.
fn build_id() -> &'static str {
    static ID: OnceLock<String> = OnceLock::new();
    ID.get_or_init(|| {
        use std::hash::{Hash, Hasher};
        let mut h = std::collections::hash_map::DefaultHasher::new();
        for (path, body) in ASSETS {
            path.hash(&mut h);
            body.hash(&mut h);
        }
        for (path, body) in IMAGES {
            path.hash(&mut h);
            body.hash(&mut h);
        }
        format!("{}-{:016x}", env!("CARGO_PKG_VERSION"), h.finish())
    })
}

/// The page as it was before the split, kept at `/legacy` for one release so an
/// operator mid show has something to fall back to.
const LEGACY: &str = include_str!("../../../ui/legacy/index.html");

/// The DOM harness, which is a development page and not part of the product.
///
/// It is 19 kB of assertions nobody running a show ever loads, and the served
/// set has a 350,000 byte budget it was eating six percent of. `GMX_UI_DEV=1`
/// puts it back at `/test/`, which is what a developer running the harness
/// sets and what CI sets.
const DEV_ASSETS: &[(&str, &str)] = &[
    ("test/headend-advanced.js", include_str!("../../../ui/test/headend-advanced.js")),
    ("test/outputs-edit.js", include_str!("../../../ui/test/outputs-edit.js")),
    ("test/headend-station.js", include_str!("../../../ui/test/headend-station.js")),
    ("test/headend-setup.js", include_str!("../../../ui/test/headend-setup.js")),
    ("test/headend-picture.js", include_str!("../../../ui/test/headend-picture.js")),
    ("test/cameras.js", include_str!("../../../ui/test/cameras.js")),
    ("test/cameras-parts.js", include_str!("../../../ui/test/cameras-parts.js")),
    ("test/headend-stub.js", include_str!("../../../ui/test/headend-stub.js")),
    ("test/index.html", include_str!("../../../ui/test/index.html")),
    ("test/run.js", include_str!("../../../ui/test/run.js")),
    ("test/watch-ways.js", include_str!("../../../ui/test/watch-ways.js")),
    ("test/store.js", include_str!("../../../ui/test/store.js")),
    ("test/store-media.js", include_str!("../../../ui/test/store-media.js")),
    ("test/store-run.js", include_str!("../../../ui/test/store-run.js")),
    ("test/store.html", include_str!("../../../ui/test/store.html")),
    ("test/source-files.js", include_str!("../../../ui/test/source-files.js")),
    ("test/mixer-settings.js", include_str!("../../../ui/test/mixer-settings.js")),
    ("test/style-links.js", include_str!("../../../ui/test/style-links.js")),
    ("test/error-actions.js", include_str!("../../../ui/test/error-actions.js")),
    ("test/source-chooser.js", include_str!("../../../ui/test/source-chooser.js")),
    ("test/text-sources.js", include_str!("../../../ui/test/text-sources.js")),
    ("test/live-data.js", include_str!("../../../ui/test/live-data.js")),
    ("test/live-data-feed.json", include_str!("../../../ui/test/live-data-feed.json")),
    ("test/graphics.js", include_str!("../../../ui/test/graphics.js")),
    ("test/gallery.js", include_str!("../../../ui/test/gallery.js")),
    ("test/media.js", include_str!("../../../ui/test/media.js")),
    ("test/media-stub.js", include_str!("../../../ui/test/media-stub.js")),
    ("test/studio.js", include_str!("../../../ui/test/studio.js")),
    ("test/transitions.js", include_str!("../../../ui/test/transitions.js")),
    ("test/take-bar.js", include_str!("../../../ui/test/take-bar.js")),
    ("test/studio-next.js", include_str!("../../../ui/test/studio-next.js")),
    ("test/scene-fix.js", include_str!("../../../ui/test/scene-fix.js")),
    ("test/green-screen.js", include_str!("../../../ui/test/green-screen.js")),
    ("test/scene-pictures.js", include_str!("../../../ui/test/scene-pictures.js")),
    ("test/monitor-resize.js", include_str!("../../../ui/test/monitor-resize.js")),
    ("test/monitor-paint.js", include_str!("../../../ui/test/monitor-paint.js")),
    ("test/monitor-rate.js", include_str!("../../../ui/test/monitor-rate.js")),
    ("test/programme-output.js", include_str!("../../../ui/test/programme-output.js")),
    ("test/dock.js", include_str!("../../../ui/test/dock.js")),
    ("test/dock-panels.js", include_str!("../../../ui/test/dock-panels.js")),
    ("test/welcome.js", include_str!("../../../ui/test/welcome.js")),
    ("test/menubar.js", include_str!("../../../ui/test/menubar.js")),
    ("test/recording-stop.js", include_str!("../../../ui/test/recording-stop.js")),
    ("test/running.js", include_str!("../../../ui/test/running.js")),
    ("test/touch.js", include_str!("../../../ui/test/touch.js")),
    ("test/page-interact.js", include_str!("../../../ui/test/page-interact.js")),
    ("test/phone.js", include_str!("../../../ui/test/phone.js")),
    ("test/phone-reach.js", include_str!("../../../ui/test/phone-reach.js")),
    ("test/phone-hands.js", include_str!("../../../ui/test/phone-hands.js")),
    // Install app on More, and which requests the service worker answers.
    ("test/install.js", include_str!("../../../ui/test/install.js")),
    ("test/plugins.js", include_str!("../../../ui/test/plugins.js")),
    ("test/plugins-stub.js", include_str!("../../../ui/test/plugins-stub.js")),
    ("test/presence.js", include_str!("../../../ui/test/presence.js")),
    ("test/touch-tray.js", include_str!("../../../ui/test/touch-tray.js")),
    ("test/tile-levels.js", include_str!("../../../ui/test/tile-levels.js")),
    ("test/source-backup.js", include_str!("../../../ui/test/source-backup.js")),
    ("test/source-backup-form.js", include_str!("../../../ui/test/source-backup-form.js")),
    // The Channels panel against a stub of the channel contract, as tests and
    // as a page to look at: /test/channels.html?scene=cards&theme=light.
    ("test/channels.js", include_str!("../../../ui/test/channels.js")),
    ("test/channels-stub.js", include_str!("../../../ui/test/channels-stub.js")),
    ("test/channels-sends.js", include_str!("../../../ui/test/channels-sends.js")),
    ("test/channels-ways.js", include_str!("../../../ui/test/channels-ways.js")),
    ("test/channels-livebox.js", include_str!("../../../ui/test/channels-livebox.js")),
    ("test/channels-default.js", include_str!("../../../ui/test/channels-default.js")),
    ("test/channels-programme.js", include_str!("../../../ui/test/channels-programme.js")),
    ("test/channels-feeds.js", include_str!("../../../ui/test/channels-feeds.js")),
    ("test/channels-rows.js", include_str!("../../../ui/test/channels-rows.js")),
    ("test/channels-local.js", include_str!("../../../ui/test/channels-local.js")),
    ("test/channels-watch-ways.js", include_str!("../../../ui/test/channels-watch-ways.js")),
    ("test/channels-preview.js", include_str!("../../../ui/test/channels-preview.js")),
    ("test/channels.html", include_str!("../../../ui/test/channels.html")),
    // hls.js against an HLS output on this core, beside a clock to the
    // millisecond: /test/hls.html?out=<output>&key=<viewer key>.
    ("test/hls.html", include_str!("../../../ui/test/hls.html")),
    ("test/hls.js", include_str!("../../../ui/test/hls.js")),
    // Renditions against a stub of the wave 2 contract, as tests and as a
    // page to look at: /test/renditions.html?scene=format.
    ("test/renditions.js", include_str!("../../../ui/test/renditions.js")),
    ("test/renditions-stub.js", include_str!("../../../ui/test/renditions-stub.js")),
    ("test/renditions-preview.js", include_str!("../../../ui/test/renditions-preview.js")),
    ("test/renditions.html", include_str!("../../../ui/test/renditions.html")),
    // Show tabs and the routing view against a stub of the wave 3 contract,
    // as tests and as a page to look at: /test/shows.html?scene=routing.
    ("test/shows.js", include_str!("../../../ui/test/shows.js")),
    ("test/shows-switch.js", include_str!("../../../ui/test/shows-switch.js")),
    ("test/shows-close.js", include_str!("../../../ui/test/shows-close.js")),
    ("test/shows-stub.js", include_str!("../../../ui/test/shows-stub.js")),
    ("test/shows-preview.js", include_str!("../../../ui/test/shows-preview.js")),
    ("test/shows.html", include_str!("../../../ui/test/shows.html")),
    // The monitoring wall, bulk add and a show's detail against a stub of
    // the wave 4 contract: /test/wall.html?scene=rows.
    ("test/wall-act.js", include_str!("../../../ui/test/wall-act.js")),
    ("test/wall-channels.js", include_str!("../../../ui/test/wall-channels.js")),
    ("test/wall-dialogs.js", include_str!("../../../ui/test/wall-dialogs.js")),
    ("test/wall-help.js", include_str!("../../../ui/test/wall-help.js")),
    ("test/wall-picture.js", include_str!("../../../ui/test/wall-picture.js")),
    ("test/wall-preview.js", include_str!("../../../ui/test/wall-preview.js")),
    ("test/wall-stub.js", include_str!("../../../ui/test/wall-stub.js")),
    ("test/wall.html", include_str!("../../../ui/test/wall.html")),
    ("test/wall.js", include_str!("../../../ui/test/wall.js")),
    // The flow map against a station of every kind of thing:
    // /test/flowmap.html?n=48, ?mixed=1, ?n=200.
    ("test/flowmap.js", include_str!("../../../ui/test/flowmap.js")),
    ("test/flowmap-stub.js", include_str!("../../../ui/test/flowmap-stub.js")),
    ("test/flowmap-preview.js", include_str!("../../../ui/test/flowmap-preview.js")),
    ("test/flowmap.html", include_str!("../../../ui/test/flowmap.html")),
    // This browser's camera: the publisher's parts and the browser channel,
    // against stubs. No camera and no socket.
    ("test/browser-devices.js", include_str!("../../../ui/test/browser-devices.js")),
    ("test/lan-devices.js", include_str!("../../../ui/test/lan-devices.js")),
    // Help > Connect an AI agent against a fake client.
    ("test/agents.js", include_str!("../../../ui/test/agents.js")),
    ("test/signin.js", include_str!("../../../ui/test/signin.js")),
    ("test/users.js", include_str!("../../../ui/test/users.js")),
    ("test/browser-channel.js", include_str!("../../../ui/test/browser-channel.js")),
    ("test/phone-camera.js", include_str!("../../../ui/test/phone-camera.js")),
    ("test/publish-retry.js", include_str!("../../../ui/test/publish-retry.js")),
    // The designer kits' behaviour, as the reference implementation answered
    // it. The TypeScript and Python suites read the same file from the
    // repository; the browser reads it from here, because the page has no file
    // system. Written by `node dev/kit-fixtures.mjs`.
    ("test/fixtures.json", include_str!("../../../ui/kits/fixtures.json")),
    // A plugin that ships a data schema and a designer block and no code, as
    // `plugin.describe` answers for it. The Python suite reads the same file,
    // so one fixture is the acceptance for both toolkits.
    ("test/designer-fixture.json", include_str!("../../../tests/fixtures/designer/lower-third.json")),
];

/// True when this process was started with `GMX_UI_DEV=1`.
fn dev_pages() -> bool {
    std::env::var("GMX_UI_DEV").is_ok_and(|v| v == "1" || v.eq_ignore_ascii_case("true"))
}

/// Where `/plugins/<name>/ui/` is read from, and where the UI is read from when
/// an operator wants to edit it without rebuilding.
struct Dirs {
    ui: Option<PathBuf>,
    plugins: PathBuf,
}

static DIRS: OnceLock<Dirs> = OnceLock::new();

/// Called once at startup with the `[control]` section. Safe to skip: the
/// defaults are the embedded page and the loader's plugins folder.
pub fn configure(ui_dir: Option<&str>, plugins_dir: Option<&str>) {
    let _ = DIRS.set(Dirs {
        ui: ui_dir.filter(|s| !s.trim().is_empty()).map(PathBuf::from),
        plugins: plugins_dir
            .filter(|s| !s.trim().is_empty())
            .map(godwinmix_host::home::expand)
            .unwrap_or_else(default_plugins_dir),
    });
}

fn dirs() -> &'static Dirs {
    DIRS.get_or_init(|| Dirs { ui: None, plugins: default_plugins_dir() })
}

fn default_plugins_dir() -> PathBuf {
    // The loader's answer, not a second copy of it. Both have to name the same
    // directory or a plugin loads and its panel and its icon come back 404,
    // which is what happened when this worked out `~/.godwinmix/plugins` for
    // itself and the loader was reading `GODWINMIX_PLUGINS_DIR` instead. The
    // desktop app sets that variable, so the two answers differed there and
    // nowhere else.
    godwinmix_core::plugin::loader::default_dir()
}

/// The whole UI, ready to `.merge()` into the control router.
///
/// Generic over the router's state because it needs none of its own: every
/// route here answers from the table or from disk, so it merges into whatever
/// state `control.rs` is carrying without knowing what that is.
pub fn router<S>() -> Router<S>
where
    S: Clone + Send + Sync + 'static,
{
    let mut router = Router::new()
        .route("/", get(|| async { asset("index.html") }))
        .route("/legacy", get(|| async { html(LEGACY) }))
        // The publisher page, by the directory URL a person types or is sent.
        .route("/join", get(|| async { asset("join/index.html") }))
        .route("/join/", get(|| async { asset("join/index.html") }))
        // The programme output page. Its scripts are relative to the folder,
        // so the bare name is sent on to it.
        .route("/programme", get(|| async { axum::response::Redirect::permanent("programme/") }))
        .route("/programme/", get(|| async { asset("programme/index.html") }))
        // The prompter page, the same way: its scripts sit beside it.
        .route("/prompter", get(|| async { axum::response::Redirect::permanent("prompter/") }))
        .route("/prompter/", get(|| async { asset("prompter/index.html") }))
        // A channel's watch page for viewers: the player and the links the
        // operator switched on. Its scripts sit beside it, as the prompter's do.
        .route("/watch", get(|| async { axum::response::Redirect::permanent("watch/") }))
        .route("/watch/", get(|| async { asset("watch/index.html") }))
        // The operator's own stylesheet, loaded after the theme. Open like the
        // themes are: it is the same for everyone and holds nothing secret.
        .route("/custom.css", get(custom_css))
        .route("/plugins/index.json", get(plugin_index))
        .route("/plugins/{name}/ui/{*path}", get(plugin_file))
        // A preset's own theme, read out of the preset it was applied from, so
        // a theme travels with the preset and needs no rebuild.
        .route("/presets/{name}/theme.css", get(preset_theme))
        // The machine's certificate authority, for a phone to trust. Public,
        // so no token: `/ca.crt` for iOS and desktops, `/ca.pem` for Android.
        .route("/ca.crt", get(|| async { authority(false) }))
        .route("/ca.pem", get(|| async { authority(true) }));
    for (path, _) in ASSETS {
        let p = *path;
        router = router.route(&format!("/{p}"), get(move || async move { asset(p) }));
    }
    for (path, _) in IMAGES {
        let p = *path;
        router = router.route(&format!("/{p}"), get(move || async move { image(p) }));
    }
    if dev_pages() {
        // A directory URL is what a person types, so it answers rather than 404s.
        router = router.route("/test/", get(|| async { dev_asset("test/index.html") }));
        for (path, _) in DEV_ASSETS {
            let p = *path;
            router = router.route(&format!("/{p}"), get(move || async move { dev_asset(p) }));
        }
        router = router.route("/test/vendor/{file}", get(dev_vendor));
    }
    router
}

/// A third party script a development page needs and the product never
/// ships, read from disk: `ui/test/vendor/` in the source tree, which
/// `dev/fetch-test-vendor.sh` fills, or `GMX_UI_VENDOR`. Only routed when
/// `GMX_UI_DEV=1`, and only plain `.js` names.
async fn dev_vendor(axum::extract::Path(file): axum::extract::Path<String>) -> Response {
    let plain = file.ends_with(".js") && file.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'.' || b == b'-');
    let dir = std::env::var_os("GMX_UI_VENDOR")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../ui/test/vendor"));
    match std::fs::read(dir.join(&file)).ok().filter(|_| plain) {
        Some(body) => ([(header::CONTENT_TYPE, "text/javascript; charset=utf-8")], body).into_response(),
        None => (
            StatusCode::NOT_FOUND,
            format!("no {file} in {}; run dev/fetch-test-vendor.sh", dir.display()),
        )
            .into_response(),
    }
}

/// One of the development pages. Only routed when `GMX_UI_DEV=1`.
fn dev_asset(path: &'static str) -> Response {
    let body = DEV_ASSETS.iter().find(|(p, _)| *p == path).map(|(_, b)| *b).unwrap_or("");
    with_headers(content_type(path), Body::from(body), path)
}

/// `/presets/<name>/theme.css`.
///
/// A preset names a theme its surface resolves, and a preset that ships its own
/// stylesheet has it at `theme_css` in the manifest. Nothing else in a preset is
/// served: this is a stylesheet route, not a file server.
/// `ui.style.set`'s stylesheet, or an empty one when there is none, so the
/// page's <link> never shows an error in the console.
async fn custom_css() -> Response {
    let css = tokio::task::spawn_blocking(crate::control::methods::ui_style::read_style).await;
    match css {
        Ok(Ok(style)) => with_headers("text/css; charset=utf-8", Body::from(style.css), "custom.css"),
        Ok(Err(e)) => (StatusCode::INTERNAL_SERVER_ERROR, e.message).into_response(),
        Err(e) => (StatusCode::INTERNAL_SERVER_ERROR, format!("reading the stylesheet stopped: {e}")).into_response(),
    }
}

async fn preset_theme(UrlPath(name): UrlPath<String>) -> Response {
    if !legible_name(&name) {
        return (StatusCode::NOT_FOUND, "no such preset").into_response();
    }
    let found = match godwinmix_core::preset::resolve(&name) {
        Ok(p) => p,
        Err(e) => return (StatusCode::NOT_FOUND, format!("{e:#}")).into_response(),
    };
    let css = found.block().ok().and_then(|b| b.theme_css.clone());
    let Some(css) = css else {
        return (
            StatusCode::NOT_FOUND,
            format!(
                "the preset '{name}' ships no stylesheet. Add `theme_css = \"theme.css\"` \
                 to its [provides.preset] table and put the file beside the manifest."
            ),
        )
            .into_response();
    };
    match found.read(&css) {
        Ok(body) => with_headers("text/css; charset=utf-8", Body::from(body), "theme.css"),
        Err(e) => (StatusCode::NOT_FOUND, format!("{e:#}")).into_response(),
    }
}

/// One embedded file, or the same file from `ui_dir` when one is configured.
fn asset(path: &'static str) -> Response {
    let kind = content_type(path);
    if path == "sw.js" {
        return worker();
    }
    if let Some(dir) = dirs().ui.as_ref() {
        if let Ok(body) = std::fs::read(dir.join(path)) {
            return with_headers(kind, Body::from(body), path);
        }
    }
    let body = ASSETS
        .iter()
        .find(|(p, _)| *p == path)
        .map(|(_, body)| *body)
        .unwrap_or("");
    with_headers(kind, Body::from(body), path)
}

/// The service worker, with this build's id where it says `__GMX_BUILD__`.
/// Read from `ui_dir` when one is set, like every other file.
fn worker() -> Response {
    let embedded = ASSETS.iter().find(|(p, _)| *p == "sw.js").map(|(_, b)| *b).unwrap_or("");
    let source = dirs()
        .ui
        .as_ref()
        .and_then(|dir| std::fs::read_to_string(dir.join("sw.js")).ok())
        .unwrap_or_else(|| embedded.to_string());
    let body = source.replace("__GMX_BUILD__", build_id());
    with_headers(content_type("sw.js"), Body::from(body), "sw.js")
}

/// One of the icons, embedded, or from `ui_dir` when one is configured.
fn image(path: &'static str) -> Response {
    let from_disk = dirs().ui.as_ref().and_then(|dir| std::fs::read(dir.join(path)).ok());
    let body = from_disk.unwrap_or_else(|| {
        IMAGES.iter().find(|(p, _)| *p == path).map(|(_, b)| b.to_vec()).unwrap_or_default()
    });
    with_headers(content_type(path), Body::from(body), path)
}

/// The authority's certificate, PEM either way. As `application/x-x509-ca-cert`
/// Safari on iOS opens it as a profile to install. Chrome on Android hands
/// that type to the system, which refuses to install an authority from a
/// browser, so `/ca.pem` is a plain download for Settings to pick up.
fn authority(download: bool) -> Response {
    let Some(pem) = crate::tls::authority::served() else {
        return (
            StatusCode::NOT_FOUND,
            "This mixer has no certificate authority of its own to offer: HTTPS is off, or [control.tls] \
             names your own certificate, whose authority is the one to trust.",
        )
            .into_response();
    };
    let (kind, disposition) = if download {
        ("application/octet-stream", "attachment; filename=\"godwinmix-authority.crt\"")
    } else {
        ("application/x-x509-ca-cert", "inline; filename=\"godwinmix-authority.crt\"")
    };
    let mut answer = with_headers(kind, Body::from(pem), "ca.crt");
    answer.headers_mut().insert(header::CONTENT_DISPOSITION, HeaderValue::from_static(disposition));
    answer
}

fn html(body: &'static str) -> Response {
    with_headers("text/html; charset=utf-8", Body::from(body), "index.html")
}

fn content_type(path: &str) -> &'static str {
    match path.rsplit('.').next() {
        Some("html") => "text/html; charset=utf-8",
        Some("js") | Some("mjs") => "text/javascript; charset=utf-8",
        Some("css") => "text/css; charset=utf-8",
        Some("json") => "application/json",
        Some("webmanifest") => "application/manifest+json",
        Some("svg") => "image/svg+xml",
        Some("png") => "image/png",
        Some("jpg") | Some("jpeg") => "image/jpeg",
        Some("woff2") => "font/woff2",
        Some("map") => "application/json",
        _ => "application/octet-stream",
    }
}

/// The policy.
///
/// `script-src 'self'` already covers `/plugins/`, because a plugin's files are
/// served from this same origin; a bare path is not a legal CSP source anyway.
/// `style-src` keeps `'unsafe-inline'` because the panels set style attributes
/// on elements they build, and a nonce cannot cover a style attribute. Scripts
/// get no such exception: there is no inline script in the page at all, which
/// is the half of the policy that stops an injected string from running.
/// `worker-src` and `manifest-src` say outright what `default-src` already
/// allowed: the service worker and the app manifest, from this origin only.
/// `img-src` names the GitHub hosts the Plugins page's pictures come from, and
/// only those: the browser loads them straight from GitHub, the core never
/// fetches one, and a picture anywhere else shows as the kind's icon.
/// `media-src` names the one host a plugin's clip comes from, for the same
/// reason.
const CSP: &str = concat!(
    "default-src 'self'; ",
    "script-src 'self'; ",
    "worker-src 'self'; ",
    "manifest-src 'self'; ",
    "style-src 'self' 'unsafe-inline'; ",
    "img-src 'self' data: blob: https://raw.githubusercontent.com https://opengraph.githubassets.com ",
    "https://repository-images.githubusercontent.com https://avatars.githubusercontent.com; ",
    "media-src 'self' blob: https://raw.githubusercontent.com; ",
    "font-src 'self' data:; ",
    "connect-src 'self' ws: wss:; ",
    "frame-src 'self'; ",
    "frame-ancestors 'self'; ",
    "base-uri 'none'; ",
    "form-action 'none'; ",
    "object-src 'none'",
);

fn with_headers(kind: &'static str, body: Body, _path: &str) -> Response {
    // Modules have stable URLs. Revalidate every asset when a build changes.
    let cache = "no-cache";
    (
        [
            (header::CONTENT_TYPE, HeaderValue::from_static(kind)),
            (header::CACHE_CONTROL, HeaderValue::from_static(cache)),
            (header::CONTENT_SECURITY_POLICY, HeaderValue::from_static(CSP)),
            (header::X_CONTENT_TYPE_OPTIONS, HeaderValue::from_static("nosniff")),
            (header::REFERRER_POLICY, HeaderValue::from_static("no-referrer")),
        ],
        body,
    )
        .into_response()
}

// ------------------------------------------------------------------ plugins

mod panels;

/// What panels are on disk, read at request time so a file dropped into
/// `~/.godwinmix/plugins/x/ui/` appears on the next reload with no restart.
///
/// A plugin may put a `panel.json` beside its code to name itself and pick its
/// slot. Without one, `panel.js` is a trusted custom element and `panel.html`
/// is a sandboxed frame, which is the smallest thing that can possibly work.
async fn plugin_index() -> Response {
    let root = &dirs().plugins;
    let mut found = Vec::new();
    if let Ok(entries) = std::fs::read_dir(root) {
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().to_string();
            if !legible_name(&name) {
                continue;
            }
            let ui = entry.path().join("ui");
            let has_module = ui.join("panel.js").is_file();
            let has_page = ui.join("panel.html").is_file();
            if !has_module && !has_page {
                continue;
            }
            let manifest: serde_json::Value = std::fs::read_to_string(ui.join("panel.json"))
                .ok()
                .and_then(|s| serde_json::from_str(&s).ok())
                .unwrap_or_else(|| json!({}));
            let tier = manifest
                .get("tier")
                .and_then(|v| v.as_str())
                .unwrap_or(if has_module { "trusted" } else { "sandboxed" });
            found.push(json!({
                "name": name,
                "id": manifest.get("id").and_then(|v| v.as_str()).unwrap_or(&format!("{name}/panel")).to_string(),
                "title": manifest.get("title").and_then(|v| v.as_str()).unwrap_or(&name).to_string(),
                "slots": manifest.get("slots").cloned().unwrap_or_else(|| json!(["sidebar"])),
                "height": manifest.get("height").cloned().unwrap_or_else(|| json!(260)),
                "tier": tier,
                "module": has_module.then(|| format!("/plugins/{name}/ui/panel.js")),
                "page": has_page.then(|| format!("/plugins/{name}/ui/panel.html")),
            }));
        }
    }
    let by_hand: Vec<String> =
        found.iter().filter_map(|p| p["name"].as_str().map(str::to_string)).collect();
    found.extend(panels::installed(root, &by_hand));
    found.sort_by(|a, b| a["name"].as_str().cmp(&b["name"].as_str()));
    let body = json!({ "plugins": found, "dir": root.display().to_string() });
    (
        [
            (header::CONTENT_TYPE, HeaderValue::from_static("application/json")),
            (header::CACHE_CONTROL, HeaderValue::from_static("no-store")),
            (header::CONTENT_SECURITY_POLICY, HeaderValue::from_static(CSP)),
        ],
        body.to_string(),
    )
        .into_response()
}

/// One file out of one plugin's `ui/` directory.
async fn plugin_file(UrlPath((name, path)): UrlPath<(String, String)>) -> Response {
    if !legible_name(&name) {
        return (StatusCode::NOT_FOUND, "no such plugin").into_response();
    }
    let Some(relative) = safe_relative(&path) else {
        return (StatusCode::NOT_FOUND, "that path is not inside the plugin's ui directory").into_response();
    };
    let by_hand = dirs().plugins.join(&name).join("ui").join(&relative);
    let file = if by_hand.is_file() {
        by_hand
    } else {
        panels::file(&dirs().plugins, &name, &relative).unwrap_or(by_hand)
    };
    match std::fs::read(&file) {
        Ok(body) => with_headers(content_type(&path), Body::from(body), &path),
        Err(_) => (
            StatusCode::NOT_FOUND,
            format!("plugin '{name}' has no ui/{path}. Put the file there and reload the page."),
        )
            .into_response(),
    }
}

/// Plugin names are slugs (principle 5), which also rules out `..` and `/`.
fn legible_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 64
        && name
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' || c == '_')
}

/// A path with no `..`, no root and no absolute prefix. Anything else is a no.
fn safe_relative(path: &str) -> Option<PathBuf> {
    if path.is_empty() || path.len() > 256 {
        return None;
    }
    let candidate = PathBuf::from(path);
    let mut out = PathBuf::new();
    for part in candidate.components() {
        match part {
            Component::Normal(p) => out.push(p),
            // `.` is harmless but there is no reason to accept it either.
            _ => return None,
        }
    }
    (!out.as_os_str().is_empty()).then_some(out)
}

#[cfg(test)]
mod imports_tests;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_page_and_its_modules_are_all_in_the_table() {
        let names: Vec<&str> = ASSETS.iter().map(|(p, _)| *p).collect();
        for wanted in [
            "index.html",
            "boot.js",
            "client/index.js",
            "client/transport-legacy.js",
            "shell/shell.js",
            "shell/selection.js",
            "panels/sources/panel.js",
            "themes/base.css",
            "themes/dark.css",
        ] {
            assert!(names.contains(&wanted), "{wanted} is not served");
        }
    }

    #[test]
    fn every_file_of_a_panel_the_shell_registers_is_in_the_table() {
        // boot.js names each panel's entry by path. A panel whose files were
        // never added here opens to nothing in a release, which the UI's own
        // tests cannot see because they serve ui/ straight from the disk.
        let names: std::collections::HashSet<&str> = ASSETS.iter().map(|(p, _)| *p).collect();
        let ui = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../ui");
        let boot = std::fs::read_to_string(ui.join("boot.js")).expect("ui/boot.js");
        for entry in boot.split('"').filter(|s| s.starts_with("./panels/") && s.ends_with("/entry.js")) {
            let dir = ui.join(entry.trim_start_matches("./")).parent().expect("a folder").to_path_buf();
            let mut stack = vec![dir];
            while let Some(d) = stack.pop() {
                for f in std::fs::read_dir(&d).expect("a panel folder").flatten() {
                    let path = f.path();
                    if path.is_dir() {
                        stack.push(path);
                        continue;
                    }
                    let rel = path.strip_prefix(&ui).expect("under ui").to_string_lossy().replace('\\', "/");
                    let shipped = rel.ends_with(".js") || rel.ends_with(".css");
                    assert!(!shipped || names.contains(rel.as_str()), "{rel} belongs to a panel boot.js registers and is not in ASSETS, so a release serves 404 for it");
                }
            }
        }
    }

    #[test]
    fn nothing_in_the_table_is_empty_or_listed_twice() {
        let mut seen = std::collections::HashSet::new();
        for (path, body) in ASSETS {
            assert!(!body.is_empty(), "{path} is empty");
            assert!(seen.insert(*path), "{path} is in the table twice");
        }
    }

    /// Every file the browser fetches to put the mixer on screen.
    ///
    /// Walked rather than listed, from `boot.js` along static imports only, so
    /// a module behind an `import()` counts as lazy exactly when it really is
    /// one and there is no table to keep honest by hand. `boot.js` fetches its
    /// panels through `import()` as well, but unconditionally and before it
    /// mounts the shell, so those are seeded in: they are eager in the only
    /// sense that matters, which is what a browser waits for on a first paint.
    /// Only the `PANELS` list is seeded. A later `import()` in `boot.js` that
    /// runs on some pages only, like the headend station's view, is lazy.
    fn eager_set() -> std::collections::BTreeSet<&'static str> {
        let mut seen = std::collections::BTreeSet::new();
        let mut stack: Vec<&'static str> = vec!["boot.js"];
        let boot = source_of("boot.js").unwrap_or("");
        let panels = boot.split("const PANELS = [").nth(1).and_then(|rest| rest.split("];").next()).unwrap_or("");
        assert!(panels.contains("./panels/"), "boot.js has no PANELS list to seed the eager set from");
        for line in panels.lines() {
            if let Some(path) = quoted(line).filter(|p| p.starts_with("./panels/")) {
                if let Some(found) = known(&path[2..]) {
                    stack.push(found);
                }
            }
        }
        while let Some(path) = stack.pop() {
            if !seen.insert(path) {
                continue;
            }
            let Some(source) = source_of(path) else { continue };
            for spec in static_imports(source) {
                if let Some(next) = resolve(path, &spec) {
                    stack.push(next);
                }
            }
        }
        seen
    }

    fn source_of(path: &str) -> Option<&'static str> {
        ASSETS.iter().find(|(p, _)| *p == path).map(|(_, body)| *body)
    }

    fn known(path: &str) -> Option<&'static str> {
        ASSETS.iter().find(|(p, _)| *p == path).map(|(p, _)| *p)
    }

    /// The first quoted string on a line, whatever the quote character.
    fn quoted(line: &str) -> Option<&str> {
        let bytes = line.as_bytes();
        let open = bytes.iter().position(|c| *c == b'"' || *c == b'\'')?;
        let quote = bytes[open];
        let rest = &line[open + 1..];
        let close = rest.find(quote as char)?;
        Some(&rest[..close])
    }

    /// The specifiers of a module's static imports. `import(` is not one.
    fn static_imports(source: &str) -> Vec<String> {
        let mut out = Vec::new();
        for line in source.lines() {
            let t = line.trim_start();
            let is_import = (t.starts_with("import ") && !t.starts_with("import("))
                || t.starts_with("} from ")
                || (t.starts_with("export ") && t.contains(" from "));
            if !is_import {
                continue;
            }
            // `import x from "y"` and `import "y"` both end in the specifier,
            // so the quoted string after `from`, or the only one, is it.
            let tail = match t.find(" from ") {
                Some(at) => &t[at..],
                None => t,
            };
            if let Some(spec) = quoted(tail) {
                out.push(spec.to_string());
            }
        }
        out
    }

    /// `../../shell/dom.js` from `panels/sources/panel.js` is `shell/dom.js`.
    fn resolve(from: &str, spec: &str) -> Option<&'static str> {
        if !spec.starts_with('.') {
            return None;
        }
        let mut parts: Vec<&str> = from.split('/').collect();
        parts.pop();
        for piece in spec.split('/') {
            match piece {
                "." => {}
                ".." => {
                    parts.pop();
                }
                other => parts.push(other),
            }
        }
        known(&parts.join("/"))
    }

    #[test]
    fn the_page_a_volunteer_opens_stays_under_468_kb() {
        // The budget from 07 Phase 3, against the set it was written about:
        // what a browser fetches to put a usable mixer on screen.
        //
        // The rule changed here when the composer landed. Before it, `ui/` was
        // small enough that everything served and everything loaded were the
        // same number and one assertion covered both. A scene designer is tens
        // of kilobytes that most sessions never open, and counting it against
        // the page a volunteer opens would measure the wrong thing: what
        // matters is the time to a usable mixer on a phone connection. So the
        // eager set is what is measured here, the whole directory is measured
        // below, and `the_designer_is_not_in_the_eager_set` keeps the line
        // between them where it is.
        //
        // Raised to 398 kB in 0.3.17, by 1 kB more, for closing a show from
        // its tab: the × on every tab and its styles (visible on the chosen
        // tab, under the pointer, and always under a finger), a middle click,
        // closed shows kept out of the row, and Ctrl+Shift+T for Reopen
        // closed show. What closing asks and does loads only when a show is
        // closed (shell/show-close.js). Measured at 407243 bytes, 1087 of
        // them for this.
        //
        // Raised to 400 kB for the Guests panel: its entry, which only
        // defines the element and fetches the panel when it is first shown,
        // its line in View, and its card and icon on the phone's More screen,
        // as the Prompter's were. Measured at 408860 bytes, about 850 of them for
        // this; the panel, the link dialog and talkback load when opened.
        //
        // Raised to 399 kB for the Prompter panel: its entry, which only
        // defines the element and fetches the panel when it is first shown,
        // its line in View, and its card and icon on the phone's More screen.
        // Measured at 407860 bytes.
        //
        // Raised to 400 kB for the Replay panel: its entry, which defines the
        // element and the three commands the I, O and P keys run and fetches
        // everything else when first shown or pressed, the three keys in the
        // map and its line in View. It has no card on the phone. Measured at
        // 409302 bytes, 1270 of them for this.
        //
        // Raised to 397 kB in 0.3.17, by 1 kB, for what a mixer page needs
        // now that its show tabs behave like a browser's: Ctrl+Tab, Ctrl+PageDown
        // and Cmd+Shift+] step through the shows, which needs a key listener
        // on the page before show-actions.js has loaded, and a redraw keeps the
        // keyboard on its tab (991 bytes). The rest is the Flow map and the
        // Flussonic import in the menus and the one line that sends a headend
        // station's page to its view. The headend view, the flow map and the
        // station check itself all load only when opened: measured at 405683
        // bytes, 1413 over 0.3.16.
        //
        // Down to 379 kB with the backup source in, by taking a tile's icon,
        // colour and kind out of client/kinds.js (client/kind-look.js), so
        // the add source table behind them loads when the picker opens, and
        // by dropping an import the Sources panel no longer used.
        //
        // Raised to 396 kB for what testers of 0.2.2 could not find: a level on
        // every input, a REC button that stops, why a destination is not
        // sending, and a clip's Repeat toggle. Measured at 382 kB.
        //
        // Raised to 372 kB for the two things a phone signed in from a code
        // needs on this page: taking the token out of the address, and the
        // button saying who else is here. Measured at 361 kB.
        //
        // Raised to 360 kB for touch.css, which is the phone's layout and so
        // belongs on exactly this page: measured at 353 kB. touch.js, the long
        // press and double tap, loads only where there is a touch screen.
        //
        // Raised again to 350 kB when the add source picker grew its device
        // rail and the outputs panel its platform flow: measured at 324 kB.
        // Source and destination setup now load when opened, leaving room
        // for dock controls without raising the budget. Raised from 250 to 300 kB before
        // that, when the scene strip and the scoped tray landed. Those are the page a volunteer opens now: a scene is a tab,
        // the tray shows what that scene draws, and adding a source puts it
        // there. Measured at 272 kB with them in. The next bytes to take back
        // are the panels whose sections open closed, which could load the way
        // the designer does, when the section is first opened.
        let eager = eager_set();
        let mut bytes: usize = eager.iter().filter_map(|p| source_of(p)).map(|b| b.len()).sum();
        // The page itself and the stylesheets it links, which no module
        // imports and every browser fetches.
        for extra in ["index.html", "themes/base.css", "themes/dock.css", "themes/touch.css", "themes/premium.css"] {
            bytes += source_of(extra).map(|b| b.len()).unwrap_or(0);
        }
        // Raised to 401 kB when the Guests and Replay panel entries landed
        // together: each alone raised it to 400 and fitted, and together they
        // came to 409872 bytes. Both panels load when first shown. Raised to
        // 402 kB for Preview after a restart, the transition panel showing the
        // mixer's default and the cutout's preparing words: measured at 410680.
        // Raised to 403 kB for signing in with a username: the page closing
        // its socket on 4401 and the refusal naming the person's role. The
        // sign in page, the Users card and the password dialogs load when
        // first needed. Measured at 411986. The custom stylesheet link and the
        // mosaic width fixes then took it to 413303, over; it came back under
        // with no raise by deleting three exports nothing imported and giving
        // the six panels that load on first show one shared element
        // (shell/lazy-panel.js) in place of six copies. Measured at 411798.
        // Raised to 408 kB for moving a panel by any of its tabs, the grip on
        // titles and tabs, the maximise and full screen buttons, a panel in
        // its own window and Esc. What those do loads on first use, from
        // shell/dock-view.js; only the buttons and the drag are here.
        // Measured at 416603. Raised to 462 kB when the Studio theme became
        // the default: the page now links themes/premium.css (43 kB, every
        // rule scoped to its theme) where it linked the 1 kB dark.css, and
        // gained the programme meter, the header's format and rate, the
        // destinations' marks and rates, the lengths on the take bar, and the
        // programme picture at the monitor's own size. Inter itself is a font
        // file and is not counted. Measured at 471021. Raised to 468 kB for
        // the peak hold drawn on every meter and the health word on each live
        // destination. Measured at 475237.
        assert!(
            bytes < 468 * 1024,
            "the page loads {} files and {bytes} bytes, over the 468 kB budget",
            eager.len()
        );
    }

    /// Everything reachable from one module by static imports, itself included.
    fn closure_of(entry: &'static str) -> std::collections::BTreeSet<&'static str> {
        let mut seen = std::collections::BTreeSet::new();
        let mut stack = vec![entry];
        while let Some(path) = stack.pop() {
            if !seen.insert(path) {
                continue;
            }
            let Some(source) = source_of(path) else { continue };
            for spec in static_imports(source) {
                if let Some(next) = resolve(path, &spec) {
                    stack.push(next);
                }
            }
        }
        seen
    }

    #[test]
    fn the_page_with_the_composer_open_stays_under_578_kb() {
        // The other half of the rule: the lazy set is not somewhere to hide
        // things. This is the heaviest thing a session can become, the page
        // plus the whole designer and the two kits only it uses, and it is the
        // number a person who actually arranges a scene pays. Raised from 450
        // to 460 kB with the page's own budget, for touch.css, and to 480 kB
        // for working with other people: who else is editing this scene, a
        // draft somebody changed underneath, and undo per person.
        let mut everything = eager_set();
        everything.extend(closure_of("panels/composer/composer.js"));
        let mut bytes: usize = everything.iter().filter_map(|p| source_of(p)).map(|b| b.len()).sum();
        for extra in ["index.html", "themes/base.css", "themes/dock.css", "themes/touch.css", "themes/premium.css", "panels/composer/composer.css"] {
            bytes += source_of(extra).map(|b| b.len()).unwrap_or(0);
        }
        // Raised to 504 kB with the page's own budget, for the same four, and
        // to 505 kB with it in 0.3.17, for the show tabs' keys: the composer's
        // own files did not grow. Measured at 516509 bytes. Raised to 507 kB
        // with the page's own budget, for closing a show from its tab, and
        // again the composer's files did not grow: measured at 518135 bytes.
        // Raised to 508 kB for the teleprompter's panel entry, the audio
        // panel's lazy desk hooks and its FX button, which landed together;
        // each alone fitted, and the composer's files did not grow. The FX
        // dialog and the desk load when first used. Measured at 519182 bytes.
        // Raised to 509 kB with the page's own budget, for the Replay panel's
        // entry and keys; the composer's files did not grow. Measured at
        // 520194 bytes. Raised to 510 kB with the page's, for the Guests and
        // Replay entries landing together: measured at 521433 bytes. Raised
        // to 511 kB for the Programme row's FX button, the After Take choice
        // in Settings, and a filter added in the composer showing at once:
        // measured at 522924 bytes. Raised to 512 kB with the page's own
        // budget, for the same three: measured at 523346 bytes. Raised to
        // 513 kB with the page's own budget, for signing in with a username;
        // the composer's files did not grow. Measured at 524652 bytes.
        // Over at 525969 after the same two changes the page's own budget
        // names, and back under with the same cuts: measured at 524464 bytes.
        // Raised to 518 kB with the page's own budget, for moving panels by
        // their tabs, maximise, full screen and panel windows; the composer's
        // files did not grow. Measured at 529269 bytes. Raised to 572 kB with
        // the page's own budget, for the Studio theme becoming the default;
        // the composer's files did not grow. Measured at 583687 bytes. Raised
        // to 578 kB with the page's own budget, for the peak hold and the
        // destinations' health. Measured at 587903 bytes.
        assert!(bytes < 578 * 1024, "the page with the composer open is {bytes} bytes, over the 578 kB budget");
    }

    #[test]
    fn nothing_served_is_unreachable() {
        // A file in the table that nothing imports, and that is not one of the
        // four entry points, is dead weight compiled into the binary. This is
        // the check that keeps the directory honest now that not everything in
        // it is fetched.
        let mut reachable = eager_set();
        reachable.extend(closure_of("panels/composer/composer.js"));
        reachable.extend(closure_of("panels/audio/pads.js"));
        reachable.extend(closure_of("panels/scenes/more.js"));
        reachable.extend(closure_of("panels/scenes/fix.js"));
        reachable.extend(closure_of("panels/scenes/marks.js"));
        reachable.extend(closure_of("panels/scenes/pictures.js"));
        reachable.extend(closure_of("client/transport-legacy.js"));
        reachable.extend(closure_of("client/schema-form.js"));
        reachable.extend(closure_of("shell/palette.js"));
        reachable.extend(closure_of("shell/settings-dialog.js"));
        reachable.extend(closure_of("panels/media/panel.js"));
        // The Replay panel, which its entry fetches when first shown.
        reachable.extend(closure_of("panels/replay/panel.js"));
        // The Media panel's dialogs: tags, Move to, a name, removing a folder.
        reachable.extend(closure_of("panels/media/edit.js"));
        reachable.extend(closure_of("shell/dock-menu.js"));
        reachable.extend(closure_of("shell/picker.js"));
        reachable.extend(closure_of("panels/sources/chooser.js"));
        reachable.extend(closure_of("panels/sources/drawer.js"));
        // The text and ticker editor, which the drawer fetches for one of those.
        reachable.extend(closure_of("panels/sources/text-editor.js"));
        // Interact, which a page source's tile, menu or drawer fetches.
        reachable.extend(closure_of("panels/sources/page-interact.js"));
        // The welcome tiles, made by Settings when asked, and the token prompt,
        // fetched only by a mixer that answers 401. Neither is on the page a
        // person opens.
        reachable.extend(closure_of("panels/welcome/panel.js"));
        reachable.extend(closure_of("shell/firstrun.js"));
        // Sources > Live data, and the button in that editor.
        reachable.extend(closure_of("panels/data/dialog.js"));
        // A graphic's fields editor, which the drawer fetches for a template source.
        reachable.extend(closure_of("panels/sources/graphic-editor.js"));
        // New scene from the green screen layout, on its first press, and the
        // key editor the composer fetches for an item with a key.
        reachable.extend(closure_of("panels/scenes/green-screen.js"));
        reachable.extend(closure_of("panels/composer/key.js"));
        reachable.extend(closure_of("panels/composer/cutout.js"));
        reachable.extend(closure_of("panels/composer/lut.js"));
        reachable.extend(closure_of("panels/composer/colour.js"));
        // Help > Connect an AI agent, on its first press.
        reachable.extend(closure_of("shell/agents.js"));
        // Help > Open on another device, on its first press.
        reachable.extend(closure_of("shell/devices.js"));
        // Help > Address and sign in, on its first press.
        reachable.extend(closure_of("shell/signin.js"));
        // The sign in page, fetched only by a mixer with accounts that
        // answered 401, and Change password from the dialog above.
        reachable.extend(closure_of("shell/signin-page.js"));
        reachable.extend(closure_of("shell/password.js"));
        reachable.extend(closure_of("client/auth.js"));
        // Mixer settings > Users, fetched when the dialog opens.
        reachable.extend(closure_of("shell/users-card.js"));
        reachable.extend(closure_of("panels/outputs/destination.js"));
        reachable.extend(closure_of("panels/channels/panel.js"));
        // The palette's Open Channels, Channels as rows and Paste several push addresses.
        reachable.extend(closure_of("panels/channels/go.js"));
        // A channel's watch link card, once the channel has a link on.
        reachable.extend(closure_of("panels/channels/watch.js"));
        reachable.extend(closure_of("shell/sandbox.js"));
        reachable.extend(closure_of("panels/welcome/tiles.js"));
        reachable.extend(closure_of("panels/welcome/after.js"));
        reachable.extend(closure_of("panels/welcome/obs-import.js"));
        reachable.extend(closure_of("shell/error-actions.js"));
        // The setup notes, the first time a piece sets itself up.
        reachable.extend(closure_of("shell/setup-note.js"));
        reachable.extend(closure_of("kits/schema/index.js"));
        reachable.extend(closure_of("shell/mixer-settings.js"));
        reachable.extend(closure_of("shell/folder-picker.js"));
        reachable.extend(closure_of("panels/multiview/studio.js"));
        // Long press and double tap, where there is a touch screen.
        reachable.extend(closure_of("shell/touch.js"));
        // The phone deck, on a screen 760px wide or less.
        reachable.extend(closure_of("shell/phone.js"));
        // A refused undo, or a draft somebody else changed underneath.
        reachable.extend(closure_of("shell/conflicts.js"));
        // The menu bar's menus, the first time one opens, and File's project
        // dialogs after that.
        reachable.extend(closure_of("shell/menus.js"));
        reachable.extend(closure_of("shell/project-open.js"));
        // The show tabs' work, the first time a tab is clicked, and New show.
        reachable.extend(closure_of("shell/show-actions.js"));
        // A station's page on a direct show: its outputs, read from the station.
        reachable.extend(closure_of("shell/direct-page.js"));
        reachable.extend(closure_of("shell/show-file.js"));
        // View > Routing, and what its cells open.
        reachable.extend(closure_of("panels/routing/view.js"));
        // Sources > More plugins, or More plugins in the add source picker.
        reachable.extend(closure_of("panels/plugins/view.js"));
        // View > Monitoring wall, and what it opens: Add shows and a show's detail.
        reachable.extend(closure_of("panels/wall/view.js"));
        reachable.extend(closure_of("panels/wall/bulk.js"));
        reachable.extend(closure_of("panels/wall/detail.js"));
        // A headend station's page, which boot.js opens on the headend view.
        reachable.extend(closure_of("panels/headend/station.js"));
        // View > Headend, or Headend view on the wall.
        reachable.extend(closure_of("panels/headend/view.js"));
        // File > Import a Flussonic config, or the button on the headend's band.
        reachable.extend(closure_of("panels/headend/import.js"));
        // The headend's setup: Add a channel, Scan a multicast feed, the
        // channel list and the profiles, each fetched by import() from the
        // band, the empty grid, the drawer or the channel list.
        for entry in ["panels/headend/editor.js", "panels/headend/scan.js", "panels/headend/channels.js", "panels/headend/profiles.js"] {
            reachable.extend(closure_of(entry));
        }
        // View > Flow map, or its button on the headend view's bar.
        reachable.extend(closure_of("panels/flowmap/view.js"));
        // Not imported: the headend player adds it with a <script>, when a
        // browser that cannot play HLS opens a channel's drawer.
        reachable.insert("vendor/hls.light.min.js");
        reachable.extend(closure_of("panels/outputs/record-start.js"));
        // The REC button in the header, or Outputs > Stop recording.
        reachable.extend(closure_of("panels/outputs/record-stop.js"));
        // The header's pill: What is running, the banner, and Stop.
        reachable.extend(closure_of("panels/header/running-watch.js"));
        reachable.extend(closure_of("panels/header/running.js"));
        reachable.extend(closure_of("panels/outputs/stream-toggle.js"));
        reachable.extend(closure_of("panels/header/banner.js"));
        // Renditions: each is fetched by an `import()` the first time it is
        // wanted, from the destination form, the Outputs panel or its rows.
        for entry in [
            "panels/outputs/views.js",
            "panels/renditions/format-step.js",
            "panels/renditions/refusal.js",
            "panels/renditions/hls-add.js",
            "panels/renditions/hls-card.js",
            "panels/renditions/plan-feed.js",
            "panels/renditions/resources.js",
        ] {
            reachable.extend(closure_of(entry));
        }
        // Not imported by this page at all: it is what a sandboxed panel's own
        // HTML imports, inside the iframe, to talk the same protocol back.
        reachable.extend(closure_of("client/sandbox-client.js"));
        // Not imported either: shell/install.js registers it by its URL.
        reachable.extend(closure_of("sw.js"));
        // The publisher: /join/ loads page.js itself, and the Sources panel
        // and the picker fetch browser-device.js when this browser's camera
        // is asked for.
        reachable.extend(closure_of("join/page.js"));
        // The programme alone on a display: /programme/ loads page.js, and the
        // Programme monitor fetches full screen and the display list when
        // first used.
        for entry in ["programme/page.js", "panels/programme/fullscreen.js", "panels/programme/displays.js"] {
            reachable.extend(closure_of(entry));
        }
        // The prompter: /prompter/ loads page.js itself, and the Prompter
        // panel's entry fetches the panel the first time it is shown.
        reachable.extend(closure_of("prompter/page.js"));
        // The viewer page: /watch/ loads page.js itself.
        reachable.extend(closure_of("watch/page.js"));
        // Each way's player and the measurement are fetched when first used.
        for entry in ["watch/play-fast.js", "watch/play-webrtc.js", "watch/play-hls.js", "watch/bench.js", "watch/fast-audio.js"] {
            reachable.extend(closure_of(entry));
        }
        reachable.extend(closure_of("panels/prompter/panel.js"));
        // PTZ cameras and ATEM switchers: Sources fetches the tiles' part
        // after it draws, the camera button and Camera on a tile's menu fetch
        // camera properties (and its empty state), Studio mode fetches the
        // Preview overlay when Preview holds a camera, the Programme header
        // and Outputs fetch the switcher chips and rows, those fetch switcher
        // properties and its connect form, and Try with simulated cameras
        // fetches the demo.
        for entry in [
            "panels/camera/tiles.js",
            "panels/camera/props.js",
            "panels/camera/props-empty.js",
            "panels/camera/preview.js",
            "panels/camera/atem-chip.js",
            "panels/camera/atem-card.js",
            "panels/camera/switcher.js",
            "panels/camera/switcher-connect.js",
            "panels/camera/demo/client.js",
        ] {
            reachable.extend(closure_of(entry));
        }
        // Guests: the entry imports the panel when it is first shown.
        reachable.extend(closure_of("panels/guests/panel.js"));
        reachable.extend(closure_of("panels/sources/browser-device.js"));
        // A phone's camera: the code and the link, when that row is pressed.
        reachable.extend(closure_of("panels/sources/phone-camera.js"));
        // Turn and fit on a tile's menu, and following the scene after a
        // remove, fetched by Sources when first used.
        reachable.extend(closure_of("panels/sources/item-look.js"));
        // A source's backup line and the programme's list of them, fetched by
        // backup-slot.js when a source first goes down or gets a backup.
        reachable.extend(closure_of("panels/sources/backup-line.js"));
        // The audio desk: the master, buses, cue and sends, which the audio
        // panel fetches when it is first put on screen.
        reachable.extend(closure_of("panels/audio/desk.js"));
        // A source's sound filters, fetched when its FX button is first pressed.
        reachable.extend(closure_of("panels/audio/chain.js"));
        reachable.extend(closure_of("panels/multiview/backup-banner.js"));
        // What Preview holds after a Take, sent to the core once somebody
        // has chosen it in Settings.
        reachable.extend(closure_of("shell/after-take.js"));
        // The Graphics gallery: entry.js imports the panel when its tab is
        // first shown, and the panel imports Edit and Make with an agent when
        // their buttons are pressed.
        for entry in ["panels/graphics/panel.js", "panels/graphics/edit.js", "panels/graphics/make.js"] {
            reachable.extend(closure_of(entry));
        }
        for (path, _) in ASSETS {
            // Data and pages: linked from a page, never imported.
            if path.ends_with(".css") || path.ends_with(".html") || path.ends_with(".json") || path.ends_with(".webmanifest") {
                continue;
            }
            assert!(reachable.contains(path), "{path} is served but nothing imports it");
        }
    }

    #[test]
    fn the_designer_is_not_in_the_eager_set() {
        // Each of these is behind an `import()`, and the comment beside it says
        // what asks for it. A change that makes one of them eager fails here
        // rather than quietly costing every page that never opens it.
        let eager = eager_set();
        for (path, who) in [
            ("panels/composer/composer.js", "a double tap on a scene tile"),
            ("panels/headend/station.js", "a headend station's page"),
            ("shell/direct-page.js", "a station's page on a direct show"),
            ("panels/headend/view.js", "View > Headend"),
            ("panels/flowmap/view.js", "View > Flow map"),
            ("shell/dock-menu.js", "workspace or panel actions"),
            ("shell/dock-view.js", "maximise, full screen, pop out or a keyboard move"),
            ("shell/phone.js", "a screen 760px wide or less"),
            ("shell/picker.js", "adding a source or dropping a URI"),
            ("panels/sources/chooser.js", "adding sources to a scene"),
            ("panels/outputs/destination.js", "adding or editing a destination"),
            ("panels/channels/panel.js", "the Channels tab or Add RTMP Channel"),
            ("panels/channels/qr.js", "a channel key being shown"),
            ("panels/channels/brands.js", "the Channels tab"),
            ("panels/graphics/panel.js", "the Graphics tab, the first time it is shown"),
            ("panels/composer/canvas.js", "the composer"),
            ("panels/composer/inspector.js", "the composer"),
            ("kits/canvas/gizmos.js", "the composer's canvas"),
            ("kits/canvas/draw.js", "the composer's canvas"),
            ("kits/schema/index.js", "the composer's inspector"),
            ("kits/schema/render.js", "the composer's inspector"),
            ("kits/protocol/predict.js", "the composer's canvas"),
            ("panels/scenes/more.js", "a right click or Ctrl+C on a scene"),
            ("panels/scenes/fix.js", "Fix on a scene whose sources are not running"),
            ("panels/scenes/marks.js", "a scene with a source that is not running"),
            ("panels/scenes/pictures.js", "the Scenes panel on screen with live pictures on"),
            ("panels/scenes/draw.js", "the Scenes panel on screen with live pictures on"),
            ("client/transport-legacy.js", "a core with no /rpc"),
            ("client/schema-form.js", "the add picker and the settings drawer"),
            ("shell/palette.js", "Ctrl+K"),
            ("shell/sandbox.js", "a sandboxed plugin panel"),
            ("panels/welcome/tiles.js", "the welcome dialog"),
            ("shell/mixer-settings.js", "Mixer settings"),
            ("shell/mixer-fields.js", "Mixer settings"),
            ("shell/mixer-form.js", "Mixer settings or a switch where a refusal was"),
            ("shell/mixer-config.js", "a switch where a refusal was"),
            ("shell/folder-picker.js", "choosing a folder on the mixer"),
            ("panels/welcome/after.js", "picking a welcome tile"),
            ("panels/welcome/checklist.js", "picking a welcome tile"),
            ("panels/welcome/install.js", "picking a welcome tile"),
            ("panels/welcome/obs-import.js", "the Import from OBS tile"),
            ("shell/error-actions.js", "a button pressed on an error toast"),
            ("panels/multiview/studio.js", "Studio mode switched on"),
            ("panels/outputs/views.js", "an output on the list or the Resources tab"),
            ("panels/renditions/format-step.js", "a destination form opened"),
            ("panels/renditions/custom.js", "a destination form opened"),
            ("panels/renditions/refusal.js", "an add the governor refused"),
            ("panels/renditions/hls-add.js", "Add destination opened"),
            ("panels/renditions/hls-card.js", "an HLS output on the list"),
            ("panels/renditions/plan-feed.js", "an output on the list"),
            ("panels/renditions/resources.js", "the Resources tab"),
            ("panels/renditions/bars.js", "the Resources tab"),
            ("shell/menus.js", "a menu opened on the menu bar"),
            ("shell/menu-actions.js", "a menu opened on the menu bar"),
            ("shell/project.js", "Save, Open or New project"),
            ("shell/show-actions.js", "a show tab clicked, or a key pressed on one"),
            ("shell/show-file.js", "New show or Switch show"),
            ("shell/restart-bar.js", "a setting waiting for a restart"),
            ("panels/routing/view.js", "View > Routing"),
            ("panels/plugins/view.js", "Sources > More plugins"),
            ("panels/plugins/card.js", "Sources > More plugins"),
            ("panels/routing/data.js", "View > Routing"),
            ("panels/routing/model.js", "View > Routing"),
            ("panels/wall/view.js", "View > Monitoring wall"),
            ("panels/headend/view.js", "View > Headend"),
            ("panels/flowmap/view.js", "View > Flow map"),
            ("panels/flowmap/map.js", "View > Flow map"),
            ("panels/headend/tile.js", "View > Headend"),
            ("panels/headend/editor.js", "Add a channel or Edit channel in the headend view"),
            ("panels/headend/scan.js", "Scan a multicast feed in the headend view"),
            ("panels/headend/channels.js", "the channel list in the headend view"),
            ("panels/headend/profiles.js", "Profiles in the headend view"),
            ("panels/headend/setup.js", "the headend's setup dialogs"),
            ("vendor/hls.light.min.js", "a channel's drawer in the headend view"),
            ("panels/wall/data.js", "View > Monitoring wall"),
            ("panels/wall/task.js", "View > Monitoring wall"),
            ("panels/wall/rows.js", "View > Monitoring wall"),
            ("panels/wall/channel-data.js", "View > Monitoring wall"),
            ("panels/wall/channel-rows.js", "View > Monitoring wall"),
            ("panels/channels/picture.js", "the Channels tab or the wall"),
            ("panels/wall/virtual.js", "View > Monitoring wall"),
            ("panels/wall/bulk.js", "Add shows, or File > New shows"),
            ("panels/wall/bulk-parse.js", "Add shows, or File > New shows"),
            ("panels/wall/detail.js", "a direct show opened on the wall"),
            ("panels/wall/detail-outputs.js", "a direct show opened on the wall"),
            ("shell/project-open.js", "Open project"),
            ("shell/settings-dialog.js", "Settings for this page"),
            ("panels/outputs/record-start.js", "Record pressed"),
            ("panels/outputs/record-stop.js", "REC or Stop recording pressed"),
            ("panels/header/running.js", "the header's pill pressed"),
            ("panels/header/banner.js", "a page opened with something already running"),
            ("panels/header/stop.js", "Stop pressed"),
            ("panels/header/running-watch.js", "the header, once the page has drawn"),
            ("panels/outputs/stream-toggle.js", "Stop streaming or Start streaming pressed"),
            ("panels/sources/browser-device.js", "this browser's camera opened"),
            ("panels/sources/phone-camera.js", "A phone's camera picked in Add source"),
            ("panels/sources/backup-line.js", "a source that goes down or has a backup"),
            ("panels/audio/desk.js", "the audio panel on screen"),
            ("panels/multiview/backup-banner.js", "a source on its backup"),
            ("panels/sources/backup-form.js", "the settings drawer"),
            ("panels/sources/page-interact.js", "Interact on a web page source"),
            ("join/publisher.js", "this browser's camera opened, or /join/"),
        ] {
            assert!(known(path).is_some(), "{path} is not served at all");
            assert!(!eager.contains(path), "{path} is fetched at load, but only {who} needs it");
        }
    }

    #[test]
    fn the_eager_set_is_the_page_and_its_panels() {
        // The walk is only worth trusting if it finds the obvious things.
        let eager = eager_set();
        for wanted in ["boot.js", "client/index.js", "shell/shell.js", "panels/sources/panel.js", "panels/scenes/panel.js", "kits/protocol/mirror.js"] {
            assert!(eager.contains(wanted), "the import walk did not reach {wanted}");
        }
    }

    #[test]
    fn every_menu_item_runs_a_command_the_page_registers() {
        // menus.json is the one menu, for the page and for the desktop app.
        // An item naming a command nothing registers would be a dead entry in
        // both, so every id has to appear, quoted, in a module that is served.
        let menus: serde_json::Value = serde_json::from_str(source_of("shell/menus.json").unwrap()).unwrap();
        let code: String = ASSETS.iter().filter(|(p, _)| p.ends_with(".js")).map(|(_, b)| *b).collect();
        let bar = source_of("shell/menubar.js").unwrap();
        for menu in menus["menus"].as_array().unwrap() {
            let title = menu["title"].as_str().unwrap();
            assert!(bar.contains(&format!("\"{title}\"]")), "menubar.js has no title {title}");
            for item in menu["items"].as_array().unwrap() {
                let Some(id) = item["command"].as_str() else { continue };
                let quoted = format!("\"{id}\"");
                assert!(code.contains(&quoted), "the menu item {id} runs a command no module registers");
            }
        }
    }

    #[test]
    fn the_page_has_no_inline_script_so_the_policy_can_be_real() {
        let page = ASSETS.iter().find(|(p, _)| *p == "index.html").unwrap().1;
        // A <script> with a src is fine; a <script> with a body is not.
        for chunk in page.split("<script").skip(1) {
            let open = chunk.split('>').next().unwrap_or("");
            assert!(open.contains("src="), "index.html has an inline script: {open}");
        }
        assert!(!CSP.contains("script-src 'self' 'unsafe-inline'"));
    }

    #[test]
    fn content_types_are_what_a_browser_needs_for_modules() {
        assert_eq!(content_type("boot.js"), "text/javascript; charset=utf-8");
        assert_eq!(content_type("themes/base.css"), "text/css; charset=utf-8");
        assert_eq!(content_type("index.html"), "text/html; charset=utf-8");
        assert_eq!(content_type("x.bin"), "application/octet-stream");
    }

    #[test]
    fn a_plugin_name_is_a_slug_and_a_traversal_is_not_one() {
        assert!(legible_name("ndi"));
        assert!(legible_name("my-plugin_2"));
        assert!(!legible_name(".."));
        assert!(!legible_name("a/b"));
        assert!(!legible_name(""));
        assert!(!legible_name("Ndi"));
    }

    #[test]
    fn a_plugin_path_cannot_climb_out_of_its_ui_directory() {
        assert!(safe_relative("panel.js").is_some());
        assert!(safe_relative("icons/cam.svg").is_some());
        assert!(safe_relative("../../../etc/passwd").is_none());
        assert!(safe_relative("/etc/passwd").is_none());
        assert!(safe_relative("./panel.js").is_none());
        assert!(safe_relative("").is_none());
    }

    #[test]
    fn the_test_page_is_a_development_page_and_not_part_of_the_product() {
        // It is served at `/test/` when GMX_UI_DEV=1 and nowhere otherwise, so
        // its 19 kB is not in the budget a volunteer's page is measured by.
        assert!(!ASSETS.iter().any(|(p, _)| p.starts_with("test/")));
        assert!(DEV_ASSETS.iter().any(|(p, _)| *p == "test/index.html"));
        assert!(DEV_ASSETS.iter().any(|(p, _)| *p == "test/run.js"));
        assert!(DEV_ASSETS.iter().any(|(p, _)| *p == "test/fixtures.json"));
    }

    #[test]
    fn the_welcome_panel_is_served() {
        for wanted in [
            "panels/welcome/panel.js",
            "panels/welcome/tiles.js",
            "panels/welcome/defaults.js",
        ] {
            assert!(ASSETS.iter().any(|(p, _)| *p == wanted), "{wanted} is not served");
        }
        // The tiles are drawn, not fetched, and small enough to stay that way.
        let tiles = ASSETS.iter().find(|(p, _)| *p == "panels/welcome/tiles.js").unwrap().1;
        for art in tiles.split("frame(").skip(1) {
            let one = art.split(");").next().unwrap_or("");
            assert!(one.len() < 2048, "one tile is {} bytes, over the 2 kB budget", one.len());
        }
    }

    #[test]
    fn the_legacy_page_is_still_here_for_one_release() {
        assert!(LEGACY.contains("<!doctype html>"), "the old single page is still served at /legacy");
        assert!(LEGACY.len() > 50_000, "the whole page moved, not a stub of it");
    }

    #[test]
    fn the_policy_names_every_directive_the_page_depends_on() {
        for directive in [
            "default-src 'self'",
            "img-src 'self' data: blob:",
            "connect-src 'self' ws: wss:",
            "frame-src 'self'",
            "object-src 'none'",
            "worker-src 'self'",
            "manifest-src 'self'",
        ] {
            assert!(CSP.contains(directive), "the policy is missing {directive}");
        }
    }

    /// Width and height out of a PNG's header, or None if it is not a PNG.
    fn png_size(bytes: &[u8]) -> Option<(u32, u32)> {
        if bytes.len() < 24 || &bytes[..8] != b"\x89PNG\r\n\x1a\n" || &bytes[12..16] != b"IHDR" {
            return None;
        }
        let word = |at: usize| u32::from_be_bytes([bytes[at], bytes[at + 1], bytes[at + 2], bytes[at + 3]]);
        Some((word(16), word(20)))
    }

    #[test]
    fn the_manifest_names_icons_that_are_served_at_the_sizes_it_says() {
        let text = source_of("manifest.webmanifest").unwrap();
        let manifest: serde_json::Value = serde_json::from_str(text).expect("the manifest is JSON");
        assert_eq!(manifest["display"], "standalone");
        assert_eq!(manifest["start_url"], "./", "relative, so a mixer behind a path prefix installs too");
        let icons = manifest["icons"].as_array().unwrap();
        for wanted in ["192x192", "512x512"] {
            assert!(icons.iter().any(|i| i["sizes"] == wanted && i["purpose"] == "any"), "no {wanted} icon");
        }
        assert!(icons.iter().any(|i| i["purpose"] == "maskable"), "no maskable icon");
        for icon in icons {
            let src = icon["src"].as_str().unwrap();
            let bytes = IMAGES.iter().find(|(p, _)| *p == src).map(|(_, b)| *b).unwrap_or_else(|| panic!("{src} is not served"));
            let (w, h) = png_size(bytes).unwrap_or_else(|| panic!("{src} is not a PNG"));
            assert_eq!(format!("{w}x{h}"), icon["sizes"].as_str().unwrap(), "{src} is not the size the manifest says");
        }
        assert_eq!(png_size(IMAGES.iter().find(|(p, _)| *p == "icons/apple-touch-icon.png").unwrap().1), Some((180, 180)));
        assert_eq!(content_type("manifest.webmanifest"), "application/manifest+json");
        assert_eq!(content_type("icons/icon-192.png"), "image/png");
    }

    #[test]
    fn the_page_links_the_manifest_and_the_apple_icon() {
        let page = source_of("index.html").unwrap();
        assert!(page.contains(r#"<link rel="manifest" href="manifest.webmanifest">"#));
        assert!(page.contains(r#"href="icons/apple-touch-icon.png""#));
        assert!(page.contains(r#"name="theme-color""#));
    }

    /// A guest's browser asked for /favicon.ico twice, on load and on going
    /// live, and was answered 404 both times.
    #[test]
    fn the_guest_page_names_its_icons() {
        let page = source_of("join/index.html").unwrap();
        assert!(page.contains(r#"<link rel="icon" href="data:image/svg+xml"#));
        let touch = r#"href="../icons/apple-touch-icon.png""#;
        assert!(page.contains(touch) && IMAGES.iter().any(|(p, _)| *p == "icons/apple-touch-icon.png"));
    }

    #[test]
    fn the_service_worker_carries_this_build_and_leaves_the_protocol_alone() {
        let source = source_of("sw.js").unwrap();
        assert!(source.contains("\"__GMX_BUILD__\""), "the placeholder the server fills in is gone");
        assert!(build_id().starts_with(env!("CARGO_PKG_VERSION")));
        assert!(!build_id().contains("__GMX_BUILD__"));
        // The paths the worker must never answer for. The DOM tests check the
        // function; this keeps the list from losing one quietly.
        for path in ["/api", "/rpc", "/ws", "/mjpeg", "/pcm", "/opus", "/whep", "/whip", "/fast", "/hls", "/metrics", "/plugins"] {
            assert!(source.contains(&format!("\"{path}\"")), "the service worker's NEVER list has no {path}");
        }
    }

    #[test]
    fn no_icon_is_empty_or_listed_twice() {
        let mut seen = std::collections::HashSet::new();
        for (path, body) in IMAGES {
            let font = path.ends_with(".woff2") && body.starts_with(b"wOF2");
            assert!(font || png_size(body).is_some(), "{path} is neither a PNG nor a WOFF2 font");
            assert!(seen.insert(*path), "{path} is in the table twice");
            assert!(!ASSETS.iter().any(|(p, _)| p == path), "{path} is in both tables");
        }
    }

    #[test]
    fn the_plugins_directory_falls_back_to_the_home_directory() {
        let dir = default_plugins_dir();
        assert!(dir.ends_with("plugins"));
        assert!(dir.to_string_lossy().contains(".godwinmix"));
    }
}

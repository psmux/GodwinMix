//! `godwinmix ctl`: drive a running mixer from the command line.
//!
//! A thin client over `/api/v1` rather than a second control path. Every
//! command builds one of the request types from `godwinmix_protocol` and reads the
//! answer back into an api type, so nothing here assembles a body by hand and
//! the CLI cannot drift from the protocol the UI and an agent use.
//!
//! The paths are not written down either: the method table gives a method
//! name its route, which is the same table the server builds its router from.
use godwinmix_protocol::types::{MixerStatus, OutputStatus, SourceStatus};
use godwinmix_protocol::{
    AddOutputRequest, AddSourceRequest, AdBreakRequest, CoreInfo, GoLiveRequest, GoLiveResult,
    ProgramState, TakeRecord, TakeRequest,
};
use anyhow::{bail, Context, Result};
use clap::Subcommand;

#[path = "ctl_params.rs"]
mod params;
#[path = "ctl_rpc.rs"]
mod ctl_rpc;
#[path = "ctl_template.rs"]
mod ctl_template;
#[path = "ctl_style.rs"]
mod ctl_style;
#[path = "ctl_sfx.rs"]
mod ctl_sfx;
#[path = "ctl_media.rs"]
mod ctl_media;
#[path = "ctl_backup.rs"]
mod ctl_backup;
use reqwest::header::{HeaderMap, HeaderValue, AUTHORIZATION};
use serde::de::DeserializeOwned;
use serde::Serialize;
use serde_json::{json, Value};
use std::path::PathBuf;

#[derive(Subcommand, Debug)]
pub enum Ctl {
    /// Show what is on air, which sources are live and how the outputs are doing.
    Status {
        /// Print the raw JSON instead of a summary.
        #[arg(long)]
        json: bool,
    },
    /// Put a scene or a source on program. With no name, the armed scene goes
    /// on air; with nothing armed either, the programme cuts to black.
    Take {
        /// A source id or a scene name. Sources are looked at first.
        name: Option<String>,
        /// Read the name as a scene even when a source shares it.
        #[arg(long)]
        scene: bool,
        /// Land the cut on this program running time, in milliseconds.
        #[arg(long)]
        at: Option<u64>,
        /// How to get there: cut, fade, move, stinger, wipe, slide, push,
        /// zoom, zoom-out, dip, box, a name the collection knows, or a
        /// transition plugin's name. A cut by default.
        #[arg(long)]
        transition: Option<String>,
        /// How long the transition takes, in milliseconds. 300 by default,
        /// and 0 is a cut whatever the type says.
        #[arg(long)]
        duration: Option<u64>,
        /// A stinger's clip: a source already in the mixer, or a file.
        #[arg(long)]
        clip: Option<String>,
        /// Which way a wipe, slide or push travels: left, right, up or down.
        #[arg(long)]
        direction: Option<String>,
        /// linear, ease-in, ease-out or ease-in-out (the default).
        #[arg(long)]
        easing: Option<String>,
        /// The colour a dip goes through: black (the default), white or
        /// #rrggbb.
        #[arg(long)]
        colour: Option<String>,
    },
    /// Take back to the shot that was on air before this one.
    Revert,
    /// What has been on air, newest first, and who put it there.
    History {
        #[arg(long, default_value_t = 20)]
        limit: u32,
    },
    /// Version, api level, features and limits of the mixer you are talking to.
    Info,
    /// List, add and remove sources.
    #[command(subcommand)]
    Source(SourceCmd),
    /// List, add and remove RTMP destinations.
    #[command(subcommand)]
    Output(OutputCmd),
    /// Build and drive scenes on a running mixer.
    #[command(subcommand)]
    Scene(SceneCmd),
    /// Graphics: what templates there are, and putting words in one.
    #[command(subcommand)]
    Graphic(GraphicCmd),
    /// Graphic templates drawn by the mixer itself: list, get, save, and a
    /// running graphic's fields.
    #[command(subcommand)]
    Template(ctl_template::TemplateCmd),
    /// The web UI's own stylesheet, applied after the theme on every page.
    #[command(subcommand)]
    Style(ctl_style::StyleCmd),
    /// Buttons viewers can click on a channel's watch page.
    #[command(subcommand)]
    Link(ctl_style::LinkCmd),
    /// The sound pad: list pads, import one, fire and stop them.
    #[command(subcommand)]
    Sfx(ctl_sfx::SfxCmd),
    /// Call any method by name, with its params as JSON or @file. The same
    /// door the web UI and the MCP server use.
    Rpc {
        /// A method name from protocol.md, such as scene.item.set.
        method: String,
        /// Its params as JSON, or @path to read them from a file.
        params: Option<String>,
    },
    /// Interrupt the programme with a clip, then rejoin live.
    Ad {
        /// Path or URI of the clip.
        uri: String,
        /// Program running time to open the break on, in milliseconds.
        #[arg(long)]
        at: Option<u64>,
        /// Source to rejoin. Defaults to whatever is on program.
        #[arg(long)]
        return_to: Option<String>,
    },
    /// Cut the current ad short.
    EndAd,
    /// The media library: list the clips, or organise them into folders
    /// and tag them (`gmx ctl media folders`, `move`, `tag`, `mkdir`).
    Media(ctl_media::MediaArgs),
    /// Put a file in the media library: a picture, a clip, an SVG template or
    /// a logo, for a source or a graphic to use. Answers the name it has there.
    Upload {
        /// The file on this machine.
        file: std::path::PathBuf,
        /// The name in the library. The file's own name when left out.
        #[arg(long)]
        name: Option<String>,
        /// The folder to put it in, `Sermons/2026`, made when missing.
        #[arg(long)]
        folder: Option<String>,
        /// A tag to give it. Repeat for more.
        #[arg(long = "tag")]
        tags: Vec<String>,
    },
    /// Put a web page on air in one go: add it as a source, add the RTMP
    /// destination if given, and take it to programme once it renders.
    Golive {
        /// The page to put on air.
        url: String,
        /// RTMP destination. Added as an output unless one already sends there.
        #[arg(long)]
        rtmp: Option<String>,
        /// "auto" or "off". See `source add --superimpose`.
        #[arg(long, default_value = "auto")]
        superimpose: String,
        /// Source id. Derived from the host when omitted.
        #[arg(long)]
        id: Option<String>,
    },
}

#[derive(Subcommand, Debug)]
pub enum SourceCmd {
    List,
    /// Add a source. The protocol is worked out from the URL.
    ///
    /// rtmp://…, https://….m3u8, rtsp://…, srt://… and file paths are all
    /// recognised. Prefix a page with web+ (web+https://host/page) to render
    /// the site itself, with its audio, as a source.
    Add {
        /// Stable id. Pass "-" to have one derived from the name or the host.
        id: String,
        /// The address. Optional when `--type` names the kind outright, which
        /// is how a plugin source with no address of its own is added.
        uri: Option<String>,
        /// The plugin qualified kind: `ndi/source`, `bars/source`. What
        /// `gmx plugin list` prints under PROVIDES. Without it the kind is
        /// worked out from the URL by scheme and rank.
        #[arg(long = "type")]
        type_id: Option<String>,
        #[arg(long)]
        name: Option<String>,
        /// Render the URL as a website (with its audio) rather than opening
        /// it as a stream. Same as writing web+ in front of it.
        #[arg(long)]
        web: bool,
        /// Websites only: "auto" decodes the page's own video outside the
        /// browser and draws the page over the top, which saves about a CPU
        /// core. Falls back to "off" without saying so when the page has no
        /// address to hand over, which is the case for YouTube and for DRM.
        #[arg(long, default_value = "off")]
        superimpose: String,
        /// A param for the kind, as key=value, repeatable: `--param size=44`,
        /// `--param text="Ada Lovelace"`. What each kind takes is in its
        /// params schema in `protocol.json`.
        #[arg(long = "param", value_name = "KEY=VALUE")]
        params: Vec<String>,
    },
    /// Change a running source's name or params. A text or a ticker takes new
    /// params on air with no rebuild.
    Set {
        id: String,
        #[arg(long)]
        name: Option<String>,
        #[arg(long = "param", value_name = "KEY=VALUE")]
        params: Vec<String>,
    },
    Remove {
        id: String,
        /// Say what it would do and change nothing.
        #[arg(long)]
        dry_run: bool,
    },
    /// What to show when a source goes down: set, clear, return, stay.
    #[command(subcommand)]
    Backup(ctl_backup::BackupCmd),
}

/// `gmx ctl scene ...`: the scene server from a command line.
///
/// Everything here is one `scene.*` call, and every one of them takes a name
/// as readily as an id, so an operator types what they see on the tile.
#[derive(Subcommand, Debug)]
pub enum SceneCmd {
    /// Every scene, with its items, its sources and whether it is armed.
    List,
    /// One scene: every item and the box it lands in.
    Get {
        scene: String,
        /// Print the raw JSON instead of a summary.
        #[arg(long)]
        json: bool,
    },
    /// Make a scene from a set of sources, laid out by how many there are.
    New {
        /// What to call it.
        name: String,
        /// The sources to put in it.
        sources: Vec<String>,
        /// A layout name instead of the one the count would pick.
        #[arg(long)]
        layout: Option<String>,
    },
    /// Put something on a scene.
    Add {
        scene: String,
        /// A source id. Leave it out and give --graphic instead.
        #[arg(required_unless_present = "graphic")]
        source: Option<String>,
        /// A graphic template id, `ograf/lower-third`. `gmx ctl graphic list`
        /// says which this mixer has.
        #[arg(long)]
        graphic: Option<String>,
        /// What to call the item. Defaults to the source's id.
        #[arg(long)]
        name: Option<String>,
    },
    /// Move or resize an item: --at X,Y and --size WxH.
    Set {
        scene: String,
        item: String,
        /// Position in canvas pixels, as X,Y.
        #[arg(long)]
        at: Option<String>,
        /// Size in canvas pixels, as WxH.
        #[arg(long)]
        size: Option<String>,
        /// 0 to 1.
        #[arg(long)]
        opacity: Option<f64>,
        /// How long the move takes, in milliseconds. 0 is a cut.
        #[arg(long)]
        duration: Option<u64>,
    },
    /// Apply a layout, making a scene or reshaping one.
    Layout {
        /// A layout name. Use --list to see them.
        #[arg(required_unless_present = "list")]
        layout: Option<String>,
        /// a=cam1,b=cam2,inset=0.4
        #[arg(long, default_value = "")]
        values: String,
        /// Reshape this scene instead of making a new one, which keeps the
        /// item ids so the change is a move and not a cut.
        #[arg(long)]
        scene: Option<String>,
        /// How long the change takes, in milliseconds.
        #[arg(long)]
        duration: Option<u64>,
        /// List the layouts this core has and what each one takes.
        #[arg(long)]
        list: bool,
    },
    /// Arm a scene, so `take` with no name puts it on air.
    Arm {
        /// Leave it out to disarm.
        scene: Option<String>,
    },
    /// Line items up on an edge: left, right, top, bottom, center-x, center-y.
    Align {
        scene: String,
        edge: String,
        items: Vec<String>,
    },
    /// Lay items out in a grid.
    Grid {
        scene: String,
        #[arg(long, default_value_t = 2)]
        cols: usize,
        items: Vec<String>,
    },
    /// Undo the last change.
    Undo,
    /// Put back what undo took away.
    Redo,
    /// Report overlaps, items off the canvas and safe area breaches.
    Check {
        /// Leave it out to check every scene.
        scene: Option<String>,
    },
    /// Delete a scene.
    Remove {
        scene: String,
        /// Say what it would do and change nothing.
        #[arg(long)]
        dry_run: bool,
    },
    /// Write the whole collection out, with its assets, as a zip or a folder.
    Export {
        /// Where to write it. A path ending .zip writes a zip; anything else
        /// writes a folder.
        path: PathBuf,
    },
    /// Read a collection bundle and add its scenes to this mixer.
    Import {
        /// The .zip that `scene export` wrote, or the folder it unpacks to.
        path: PathBuf,
    },
    /// Copy one scene's geometry onto another's items, matched by name.
    CopyLayout {
        from: String,
        to: String,
        /// "name" or "order".
        #[arg(long, default_value = "name")]
        r#match: String,
    },
}

/// `gmx ctl graphic ...`
#[derive(Subcommand, Debug)]
pub enum GraphicCmd {
    /// Every graphic template this mixer has, with what each one takes.
    List,
    /// The fields one graphic takes, as JSON Schema.
    Schema {
        /// A graphic id, `ograf/lower-third`.
        graphic: String,
    },
    /// Put words into a graphic that is on a scene, by field name.
    Apply {
        /// A graphic id, `ograf/lower-third`.
        graphic: String,
        /// A field and its value: --set name="Ada Lovelace". Repeatable.
        #[arg(long = "set", value_name = "FIELD=VALUE")]
        set: Vec<String>,
        /// Which placement, by the name you gave the item. Left out, every
        /// placement of this graphic is filled.
        #[arg(long)]
        item: Option<String>,
        /// Bring it on after filling it in.
        #[arg(long)]
        play: bool,
        /// Take it off.
        #[arg(long)]
        stop: bool,
    },
}

#[derive(Subcommand, Debug)]
pub enum OutputCmd {
    List,
    Add {
        id: String,
        uri: String,
        /// "own" reconnects fast; "cdn" backs off harder.
        #[arg(long, default_value = "own")]
        policy: String,
    },
    Remove {
        id: String,
        /// Say what it would do and change nothing.
        #[arg(long)]
        dry_run: bool,
    },
    /// Force a reconnect.
    Reconnect {
        id: String,
    },
    /// Stop sending to a destination and keep its address and key.
    Stop {
        id: String,
    },
    /// Send to a stopped destination again.
    Start {
        id: String,
    },
}

pub async fn run(base: &str, token: Option<&str>, cmd: Ctl) -> Result<()> {
    let api = Api::new(base, token)?;
    let api = &api;
    match cmd {
        Ctl::Status { json } => status(api, json).await?,
        Ctl::Take { name, scene, at, transition, duration, clip, direction, easing, colour } => {
            let transition = transition.map(|type_id| {
                let mut params = serde_json::Map::new();
                for (key, value) in
                    [("clip", clip), ("direction", direction), ("easing", easing), ("colour", colour)]
                {
                    if let Some(value) = value {
                        params.insert(key.into(), serde_json::Value::String(value));
                    }
                }
                godwinmix_protocol::requests::Transition::Full(
                    godwinmix_protocol::requests::TransitionRequest {
                        type_id,
                        duration_ms: duration,
                        params,
                    },
                )
            });
            let as_scene =
                TakeRequest { source: None, scene: name.clone(), transition: transition.clone(), at_running_time_ms: at };
            let state: ProgramState = if scene || name.is_none() {
                api.call("program.take", None, &as_scene).await?
            } else {
                // Sources first, then a scene of that name, as the help says.
                // The mixer reads `source` as a source only, so `take comp`
                // with a scene called comp was refused as "no source 'comp'".
                let as_source = TakeRequest { source: name, scene: None, transition, at_running_time_ms: at };
                match api.call("program.take", None, &as_source).await {
                    Ok(state) => state,
                    Err(e) => api.call("program.take", None, &as_scene).await.map_err(|_| e)?,
                }
            };
            println!("on program: {}", on_air(&state));
        }
        Ctl::Revert => {
            let state: ProgramState = api.call("program.revert", None, &()).await?;
            println!("on program: {}", on_air(&state));
        }
        Ctl::History { limit } => {
            let takes: Vec<TakeRecord> =
                api.get("program.history", None, &[("limit", limit.to_string())]).await?;
            for t in takes {
                println!(
                    "{:>10} ms  {:<12} by {}",
                    t.at_running_time_ms,
                    t.source.as_deref().unwrap_or("black"),
                    t.by
                );
            }
        }
        Ctl::Info => info(api).await?,
        Ctl::Source(cmd) => source(api, cmd).await?,
        Ctl::Output(cmd) => output(api, cmd).await?,
        Ctl::Scene(cmd) => scene(api, cmd).await?,
        Ctl::Graphic(cmd) => graphic(api, cmd).await?,
        Ctl::Template(cmd) => ctl_template::run(api, cmd).await?,
        Ctl::Style(cmd) => ctl_style::style(api, cmd).await?,
        Ctl::Link(cmd) => ctl_style::link(api, cmd).await?,
        Ctl::Sfx(cmd) => ctl_sfx::run(api, cmd).await?,
        Ctl::Rpc { method, params } => ctl_rpc::run(api, &method, ctl_rpc::params(params.as_deref())?).await?,
        Ctl::Ad { uri, at, return_to } => {
            let req = AdBreakRequest { uri: uri.clone(), at_running_time_ms: at, return_to };
            let _: Value = api.call("adbreak.start", None, &req).await?;
            println!("ad break: {uri}");
        }
        Ctl::EndAd => {
            let _: Value = api.call("adbreak.end", None, &()).await?;
            println!("ad break ended");
        }
        Ctl::Golive { url, rtmp, superimpose, id } => {
            let req = GoLiveRequest { url, rtmp, superimpose: Some(superimpose), id };
            let reply: GoLiveResult = api.call("program.golive", None, &req).await?;
            println!(
                "source {} is {:?}; it goes on programme as soon as it is live{}",
                reply.source,
                reply.state,
                match &reply.output {
                    Some(o) => format!(", sending to output {o}"),
                    None => String::new(),
                }
            );
        }
        Ctl::Upload { file, name, folder, tags } => {
            let name = match name {
                Some(n) => n,
                None => file.file_name().map(|n| n.to_string_lossy().into_owned()).context("the file has no name; pass --name")?,
            };
            let bytes = std::fs::read(&file).with_context(|| format!("reading {}", file.display()))?;
            let answer = api.upload(&name, folder.as_deref(), &tags, bytes).await?;
            println!("{}", answer.get("name").and_then(Value::as_str).unwrap_or(&name));
        }
        Ctl::Media(args) => ctl_media::run(api, args).await?,
    }
    Ok(())
}

async fn status(api: &Api, json: bool) -> Result<()> {
    if json {
        let raw: Value = api.get("core.status", None, &[]).await?;
        println!("{}", serde_json::to_string_pretty(&raw)?);
        return Ok(());
    }
    let s: MixerStatus = api.get("core.status", None, &[]).await?;
    println!("program : {}", on_air_words(&s.scene, &s.program));
    if let Some(ad) = &s.ad {
        println!("ad      : {} ({})", if ad.on_air { "on air" } else { "armed" }, ad.uri);
    }
    println!(
        "backend : {} ({})",
        s.backend.video_encoder,
        if s.backend.hardware_accelerated { "hardware" } else { "software" }
    );
    for src in &s.sources {
        println!("source  : {}", source_line(src));
    }
    for o in &s.outputs {
        println!(
            "output  : {:<10} {:<13} {} reconnects",
            o.id,
            format!("{:?}", o.state).to_lowercase(),
            o.reconnects
        );
    }
    Ok(())
}

async fn info(api: &Api) -> Result<()> {
    let info: CoreInfo = api.get("core.info", None, &[]).await?;
    println!("core     : {} {}", info.core, info.version);
    println!("api      : level {} (compatible from {})", info.api_level, info.api_compatible);
    println!("canvas   : {}x{} at {} fps", info.canvas.width, info.canvas.height, info.canvas.fps);
    println!("features : {}", info.features.join(", "));
    if let Some(t) = info.token {
        println!("token    : {} ({}), confirm {}", t.id, t.scopes.join("+"), t.confirm);
    }
    if info.rehearsal {
        println!("rehearsal: this core refuses output.add");
    }
    Ok(())
}

async fn source(api: &Api, cmd: SourceCmd) -> Result<()> {
    match cmd {
        SourceCmd::List => {
            let sources: Vec<SourceStatus> = api.get("source.list", None, &[]).await?;
            for s in &sources {
                println!("{}", source_line(s));
            }
        }
        SourceCmd::Add { id, uri, type_id, name, web, superimpose, params: flags } => {
            let type_id = type_id.map(|t| t.trim().to_string()).filter(|t| !t.is_empty());
            // A kind named outright needs no address, but the core still wants
            // a `uri` to key an id off. The type is the honest answer to "what
            // is this", so it is what goes there.
            let uri = match (uri, &type_id) {
                (Some(u), _) => u,
                (None, Some(t)) => t.clone(),
                (None, None) => anyhow::bail!(
                    "a source needs an address, or a `--type` naming the kind.                      `gmx plugin list` prints the types this mixer has."
                ),
            };
            let mut params = serde_json::Map::new();
            let given = params::parse(&flags)?;
            if !given.is_empty() {
                params.insert("params".into(), Value::Object(given));
            }
            if let Some(t) = type_id {
                // Rides underneath the fields the core knows, which is the
                // seam a plugin's `type` reaches its config through.
                params.insert("type".into(), Value::String(t));
            }
            let req = AddSourceRequest {
                id: (id != "-").then_some(id),
                name,
                uri,
                kind: web.then(|| "web".to_string()),
                superimpose: Some(superimpose),
                params,
            };
            // The whole record comes back, so the id it actually got is in the
            // answer and nobody has to diff the status to find out.
            let added: SourceStatus = api.call("source.add", None, &req).await?;
            println!("added source {} ({:?})", added.id, added.state);
        }
        SourceCmd::Set { id, name, params: flags } => {
            let mut body = serde_json::json!({ "params": params::parse(&flags)? });
            if let Some(name) = name {
                body["name"] = Value::String(name);
            }
            let set: SourceStatus = api.call("source.set", Some(&id), &body).await?;
            println!("set source {} ({:?})", set.id, set.state);
        }
        SourceCmd::Remove { id, dry_run } => {
            let body: Value = api.call_with("source.remove", Some(&id), &(), dry_run).await?;
            if dry_run {
                for line in body["diff"].as_array().into_iter().flatten() {
                    println!("would {}", line.as_str().unwrap_or_default());
                }
            } else {
                println!("removed source {id}");
            }
        }
        SourceCmd::Backup(cmd) => ctl_backup::run(api, cmd).await?,
    }
    Ok(())
}

async fn output(api: &Api, cmd: OutputCmd) -> Result<()> {
    match cmd {
        OutputCmd::List => {
            let outputs: Vec<OutputStatus> = api.get("output.list", None, &[]).await?;
            for o in &outputs {
                println!(
                    "{:<12} {:<13} {} reconnects, {:.1}s buffered",
                    o.id,
                    format!("{:?}", o.state).to_lowercase(),
                    o.reconnects,
                    o.queue_secs
                );
            }
        }
        OutputCmd::Add { id, uri, policy } => {
            let req = AddOutputRequest {
                id: id.clone(),
                uri,
                policy: Some(policy),
                rendition: None,
                params: Default::default(),
            };
            let added: OutputStatus = api.call("output.add", None, &req).await?;
            println!("added output {} to {}", added.id, added.uri_host);
        }
        OutputCmd::Remove { id, dry_run } => {
            let body: Value = api.call_with("output.remove", Some(&id), &(), dry_run).await?;
            if dry_run {
                for line in body["diff"].as_array().into_iter().flatten() {
                    println!("would {}", line.as_str().unwrap_or_default());
                }
            } else {
                println!("removed output {id}");
            }
        }
        OutputCmd::Reconnect { id } => {
            let _: OutputStatus = api.call("output.reconnect", Some(&id), &()).await?;
            println!("reconnecting output {id}");
        }
        OutputCmd::Stop { id } => {
            let _: OutputStatus = api.call("output.stop", Some(&id), &()).await?;
            println!("stopped output {id}; its address and key are kept for gmx ctl output start {id}");
        }
        OutputCmd::Start { id } => {
            let _: OutputStatus = api.call("output.start", Some(&id), &()).await?;
            println!("starting output {id}");
        }
    }
    Ok(())
}

/// What is on air, in the words an operator uses for it.
fn on_air(state: &ProgramState) -> String {
    on_air_words(&state.scene, &state.program)
}

/// The same from a scene and a source, which `core.status` carries as well:
/// a scene on air is named rather than called black.
fn on_air_words(scene: &Option<String>, program: &Option<String>) -> String {
    match (scene, program) {
        (Some(scene), Some(source)) => format!("{scene} (the source {source})"),
        (Some(scene), None) => scene.clone(),
        (None, Some(source)) => source.clone(),
        (None, None) => "black".into(),
    }
}

/// One source, the way an operator reads it.
///
/// The superimposed mark is the only feedback that the handover really
/// happened: `--superimpose auto` falls back quietly, so a page that could not
/// give up its media looks exactly like one that never asked, and the
/// difference is about a core of CPU.
fn source_line(s: &SourceStatus) -> String {
    format!(
        "{:<10} {:<10} {}{}{}",
        s.id,
        format!("{:?}", s.state).to_lowercase(),
        s.uri,
        if s.superimposed() { "  (superimposed)" } else { "" },
        ctl_backup::note(s).map(|n| format!("  ({n})")).unwrap_or_default()
    )
}

/// Where the mixer is and how to be let in. The token, when there is one,
/// rides as a default header so no call site can forget it.
/// A thin client over `/api/v1`, shared with the subcommands in `cli/` so that
/// `gmx plugin list` and `gmx ctl status` reach the mixer the same way.
pub struct Api {
    base: String,
    client: reqwest::Client,
}

impl Api {
    pub fn new(base: &str, token: Option<&str>) -> Result<Self> {
        let mut headers = HeaderMap::new();
        if let Some(t) = token.map(str::trim).filter(|t| !t.is_empty()) {
            let mut v = HeaderValue::from_str(&format!("Bearer {t}"))
                .context("the token has characters a header cannot carry")?;
            v.set_sensitive(true);
            headers.insert(AUTHORIZATION, v);
        }
        // A deadline, so a core whose mixer loop has wedged is an error
        // that names the state rather than a command that never returns.
        // Every method answers inside five seconds and the long ones hand
        // back a task, so a minute is generous; a slow link can raise it.
        let timeout = std::env::var("GODWINMIX_HTTP_TIMEOUT_SECS")
            .ok()
            .and_then(|s| s.trim().parse::<u64>().ok())
            .filter(|s| *s > 0)
            .unwrap_or(60);
        let client = reqwest::Client::builder()
            .default_headers(headers)
            .timeout(std::time::Duration::from_secs(timeout))
            .build()
            .context("building the HTTP client")?;
        Ok(Self { base: base.trim_end_matches('/').to_string(), client })
    }

    /// The route one method sits at, with the id filled in.
    ///
    /// The same method table the server builds its router from, so a path is
    /// never written twice.
    fn route(&self, method: &str, id: Option<&str>) -> Result<(reqwest::Method, String)> {
        let rest = ctl_rpc::rest_of(method)
            .with_context(|| format!("{method} has no REST route"))?;
        let path = match id {
            Some(id) => rest.path.replace("{id}", &urlencode(id)),
            None => rest.path.clone(),
        };
        let verb = reqwest::Method::from_bytes(rest.http.as_bytes())
            .with_context(|| format!("{} is not an HTTP method", rest.http))?;
        Ok((verb, format!("{}{path}", self.base)))
    }

    /// A file into the media library, as `POST /api/v1/media/upload` takes it:
    /// the bytes as the body, the name in the query.
    pub async fn upload(&self, name: &str, folder: Option<&str>, tags: &[String], bytes: Vec<u8>) -> Result<Value> {
        let url = format!("{}/api/v1/media/upload", self.base);
        let mut query = vec![("name", name.to_string())];
        if let Some(f) = folder {
            query.push(("folder", f.to_string()));
        }
        if !tags.is_empty() {
            query.push(("tags", tags.join(",")));
        }
        let r = self
            .client
            .post(&url)
            .query(&query)
            .body(bytes)
            .send()
            .await
            .with_context(|| format!("uploading {name} to {url}"))?;
        read("media.upload", r).await
    }

    /// A read, with query parameters.
    pub async fn get<T: DeserializeOwned>(
        &self,
        method: &str,
        id: Option<&str>,
        query: &[(&str, String)],
    ) -> Result<T> {
        let (verb, url) = self.route(method, id)?;
        let r = self
            .client
            .request(verb, &url)
            .query(query)
            .send()
            .await
            .with_context(|| format!("calling {method} at {url}"))?;
        read(method, r).await
    }

    pub async fn call<Req: Serialize, T: DeserializeOwned>(
        &self,
        method: &str,
        id: Option<&str>,
        req: &Req,
    ) -> Result<T> {
        self.call_with(method, id, req, false).await
    }

    async fn call_with<Req: Serialize, T: DeserializeOwned>(
        &self,
        method: &str,
        id: Option<&str>,
        req: &Req,
        dry_run: bool,
    ) -> Result<T> {
        let mut body = serde_json::to_value(req).unwrap_or(Value::Null);
        if !body.is_object() {
            body = Value::Object(Default::default());
        }
        // A route with `{id}` in it and no id given takes the request's own
        // name for it into the path. Left in the body, beside the literal
        // `{id}` the path kept, the core read two names for one thing and
        // `gmx ctl scene remove` was refused as a duplicate field.
        let named = match id {
            Some(_) => None,
            None if ctl_rpc::rest_of(method).is_some_and(|r| r.path.contains("{id}")) => take_id(&mut body),
            None => None,
        };
        let id = id.or(named.as_deref());
        let (verb, url) = self.route(method, id)?;
        if dry_run {
            if let Some(map) = body.as_object_mut() {
                map.insert("dry_run".into(), Value::Bool(true));
            }
        }
        // A read goes as a GET, and the core reads a GET's params from its
        // query, not from a body. `gmx ctl scene export show.zip` sent the
        // format and the path as a body, the core answered with the plain
        // document, and the command said "wrote show.zip" for a file that
        // was never written. A read of one member names it in the path, which
        // is all it takes; its body repeats the name under another key and the
        // core refuses the two as a duplicate, so that body is not sent.
        let request = if verb == reqwest::Method::GET {
            let query = if id.is_none() { query_of(&body) } else { Vec::new() };
            self.client.request(verb, &url).query(&query)
        } else {
            self.client.request(verb, &url).json(&body)
        };
        let r = request.send().await.with_context(|| format!("calling {method} at {url}"))?;
        read(method, r).await
    }
}

/// The field a request names its member by, taken out of the body: `id`,
/// else `scene`, else `source`, the first that is a string.
fn take_id(body: &mut Value) -> Option<String> {
    let map = body.as_object_mut()?;
    let key = ["id", "scene", "source"].into_iter().find(|k| map.get(*k).is_some_and(Value::is_string))?;
    map.remove(key).and_then(|v| v.as_str().map(str::to_string))
}

#[cfg(test)]
#[test]
fn a_member_named_in_the_body_moves_into_the_path() {
    let mut body = serde_json::json!({"scene": "Live", "dry_run": true});
    assert_eq!(take_id(&mut body).as_deref(), Some("Live"));
    assert_eq!(body, serde_json::json!({"dry_run": true}));
    let mut none = serde_json::json!({"name": "x"});
    assert_eq!(take_id(&mut none), None);
}

/// An object's fields as query pairs: a string as itself, anything else as
/// its JSON, which is how the core reads a number or a bool back.
fn query_of(body: &Value) -> Vec<(String, String)> {
    let Some(map) = body.as_object() else { return Vec::new() };
    map.iter()
        .filter(|(_, v)| !v.is_null())
        .map(|(k, v)| (k.clone(), v.as_str().map(str::to_string).unwrap_or_else(|| v.to_string())))
        .collect()
}

/// Percent encode an id for a path segment. Ids are slugs, so this is a guard
/// rather than a general encoder.
fn urlencode(id: &str) -> String {
    id.bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                (b as char).to_string()
            }
            other => format!("%{other:02X}"),
        })
        .collect()
}

/// Surface the mixer's own reason for refusing.
///
/// `/api/v1` has one error shape, so the message is read out of it rather than
/// guessed at from a status code. The message names the current state and the
/// next step, which is exactly what a person at a terminal needs.
async fn read<T: DeserializeOwned>(method: &str, r: reqwest::Response) -> Result<T> {
    let status = r.status();
    let text = r.text().await.unwrap_or_default();
    if !status.is_success() {
        bail!("{method}: {}", refusal_message(&text, status));
    }
    if text.trim().is_empty() {
        return serde_json::from_str("null").context("decoding an empty response");
    }
    serde_json::from_str(&text).with_context(|| format!("decoding the answer to {method}"))
}

/// The sentence out of a refusal.
///
/// `/api/v1` has one error shape, so the message is read out of it rather than
/// guessed at from a status code. A legacy route answers plain text, and that
/// falls through unchanged. Something that is not this mixer at all answers
/// with no body, and then the status is all there is to say; an empty message
/// after the method name tells the reader nothing, and that used to be what
/// they got when they pointed `gmx` at the wrong port.
fn refusal_message(text: &str, status: reqwest::StatusCode) -> String {
    let message = serde_json::from_str::<Value>(text)
        .ok()
        .and_then(|v| v["error"]["message"].as_str().map(String::from))
        .unwrap_or_else(|| text.trim().to_string());
    if !message.is_empty() {
        return message;
    }
    format!(
        "the server answered {status} with no message. Check that a GodwinMix core is \
         listening where --url points, and that nothing else is on that port."
    )
}

// ---------------------------------------------------------------------------
// `gmx ctl scene ...`
//
// A thin client like the rest of this file: each arm builds one request and
// prints what came back. Nothing here decides anything about a scene; the
// scene server does, and an error it sends already names the next step.
// ---------------------------------------------------------------------------

/// `gmx ctl graphic ...`: the three calls graphics need, on the command line.
async fn graphic(api: &Api, cmd: GraphicCmd) -> Result<()> {
    match cmd {
        GraphicCmd::List => {
            let listing: Value = api.get("scene.graphic.list", None, &[]).await?;
            let graphics = listing["graphics"].as_array().cloned().unwrap_or_default();
            if graphics.is_empty() {
                println!(
                    "no graphics. Install one with `gmx plugin add <name>`, or write one \
                     with `gmx plugin new --kind graphic <name>`."
                );
            }
            for g in &graphics {
                let fields: Vec<&str> = g["ograf"]["schema"]["properties"]
                    .as_object()
                    .into_iter()
                    .flatten()
                    .map(|(k, _)| k.as_str())
                    .collect();
                println!(
                    "{:<28} {:<24} {} step(s)  {}",
                    g["type_id"].as_str().unwrap_or("?"),
                    g["ograf"]["name"].as_str().unwrap_or(""),
                    g["ograf"]["stepCount"].as_u64().unwrap_or(1),
                    fields.join(", ")
                );
            }
        }
        GraphicCmd::Schema { graphic } => {
            let answer: Value =
                api.get("scene.item.schema", None, &[("type", graphic)]).await?;
            println!("{}", serde_json::to_string_pretty(&answer["schema"])?);
        }
        GraphicCmd::Apply { graphic, set, item, play, stop } => {
            let mut values = serde_json::Map::new();
            for pair in &set {
                let (key, value) = pair.split_once('=').with_context(|| {
                    format!("--set takes FIELD=VALUE, not {pair:?}")
                })?;
                // A value that is JSON is taken as JSON, so a number stays a
                // number and a boolean stays a boolean. Anything else is text,
                // which is what a name is.
                let parsed =
                    serde_json::from_str(value).unwrap_or_else(|_| Value::from(value));
                values.insert(key.to_string(), parsed);
            }
            let answer: Value = api
                .call(
                    "scene.apply_graphic",
                    None,
                    &json!({
                        "graphic": graphic,
                        "values": values,
                        "item": item,
                        "play": play,
                        "stop": stop,
                    }),
                )
                .await?;
            let names: Vec<&str> =
                answer["names"].as_array().into_iter().flatten().filter_map(Value::as_str).collect();
            println!(
                "{} on {}{}",
                answer["graphic"].as_str().unwrap_or(&graphic),
                if names.is_empty() { "nothing".to_string() } else { names.join(", ") },
                if play { ", playing" } else if stop { ", off" } else { "" }
            );
            for (key, value) in answer["values"].as_object().into_iter().flatten() {
                println!("  {key:<16} {value}");
            }
        }
    }
    Ok(())
}

async fn scene(api: &Api, cmd: SceneCmd) -> Result<()> {
    match cmd {
        SceneCmd::List => {
            let listing: Value = api.get("scene.list", None, &[]).await?;
            for s in listing["scenes"].as_array().into_iter().flatten() {
                println!(
                    "{:<24} {:>2} item(s)  {}{}",
                    s["name"].as_str().unwrap_or("?"),
                    s["items"].as_u64().unwrap_or(0),
                    sources_of(s),
                    if s["armed"].as_bool().unwrap_or(false) { "  (armed)" } else { "" }
                );
            }
        }
        SceneCmd::Get { scene, json } => {
            // In the path, where the route names it. With no id the path kept
            // a literal `{id}`, which the core reads as the scene's id beside
            // the `scene` in the query, and it refused the two as duplicates.
            let view: Value = api.get("scene.get", Some(&scene), &[]).await?;
            if json {
                println!("{}", serde_json::to_string_pretty(&view)?);
                return Ok(());
            }
            print_scene(&view);
        }
        SceneCmd::New { name, sources, layout } => {
            let view: Value = api
                .call(
                    "scene.create_from",
                    None,
                    &json!({ "sources": sources, "layout": layout, "name": name }),
                )
                .await?;
            print_scene(&view);
        }
        SceneCmd::Add { scene, source, graphic, name } => {
            let content = match (&graphic, &source) {
                (Some(g), _) => json!({ "graphic": g }),
                (None, Some(s)) => json!({ "source": s }),
                (None, None) => bail!("give a source id, or --graphic <id>"),
            };
            let view: Value = api
                .call(
                    "scene.item.add",
                    None,
                    &json!({ "scene": scene, "content": content, "name": name }),
                )
                .await?;
            print_scene(&view);
        }
        SceneCmd::Export { path } => {
            let zip = path.extension().is_some_and(|e| e.eq_ignore_ascii_case("zip"));
            let answer: Value = api
                .call(
                    "scene.export",
                    None,
                    &json!({
                        "format": if zip { "zip" } else { "dir" },
                        "path": path.display().to_string(),
                    }),
                )
                .await?;
            let bundle = &answer["bundle"];
            println!(
                "wrote {} ({} asset(s), {} plugin(s) needed)",
                answer["path"].as_str().unwrap_or(&path.display().to_string()),
                bundle["assets"].as_array().map(Vec::len).unwrap_or(0),
                bundle["requires"].as_array().map(Vec::len).unwrap_or(0)
            );
            for line in bundle["skipped"].as_array().into_iter().flatten() {
                println!("  skipped {}", line.as_str().unwrap_or("?"));
            }
        }
        SceneCmd::Import { path } => {
            let report: Value = api
                .call("scene.import", None, &json!({ "path": path.display().to_string() }))
                .await?;
            let scenes: Vec<&str> =
                report["scenes"].as_array().into_iter().flatten().filter_map(Value::as_str).collect();
            println!(
                "added {} scene(s), {} item(s): {}",
                scenes.len(),
                report["items"].as_u64().unwrap_or(0),
                scenes.join(", ")
            );
            for line in report["missing_plugins"].as_array().into_iter().flatten() {
                println!("  needs a plugin that is not installed: {}", line.as_str().unwrap_or("?"));
            }
            for entry in report["relink"].as_array().into_iter().flatten() {
                println!(
                    "  relink {}: {} (used by {})",
                    entry["path"].as_str().unwrap_or("?"),
                    entry["reason"].as_str().unwrap_or("?"),
                    entry["items"]
                        .as_array()
                        .into_iter()
                        .flatten()
                        .filter_map(Value::as_str)
                        .collect::<Vec<_>>()
                        .join(", ")
                );
            }
        }
        SceneCmd::Set { scene, item, at, size, opacity, duration } => {
            let mut transform = serde_json::Map::new();
            if let Some(at) = at {
                let (x, y) = pair(&at, ',')?;
                transform.insert("position".into(), json!({ "x": x, "y": y }));
            }
            if let Some(size) = size {
                let (w, h) = pair(&size, 'x')?;
                transform.insert("frame".into(), json!({ "w": w, "h": h }));
            }
            let mut props = serde_json::Map::new();
            if !transform.is_empty() {
                props.insert("transform".into(), Value::Object(transform));
            }
            if let Some(o) = opacity {
                props.insert("opacity".into(), json!(o));
            }
            if props.is_empty() {
                bail!("nothing to set. Use --at X,Y, --size WxH or --opacity 0..1");
            }
            let view: Value = api
                .call(
                    "scene.item.set",
                    None,
                    &json!({ "scene": scene, "item": item, "props": props, "duration_ms": duration }),
                )
                .await?;
            print_scene(&view);
        }
        SceneCmd::Layout { layout, values, scene, duration, list } => {
            if list {
                let listing: Value = api.get("scene.layout.list", None, &[]).await?;
                for l in listing["layouts"].as_array().into_iter().flatten() {
                    println!(
                        "{:<16} sources: {}",
                        l["name"].as_str().unwrap_or("?"),
                        l["sources"]
                            .as_array()
                            .map(|a| a
                                .iter()
                                .filter_map(|v| v.as_str())
                                .collect::<Vec<_>>()
                                .join(", "))
                            .unwrap_or_default()
                    );
                }
                return Ok(());
            }
            let view: Value = api
                .call(
                    "scene.apply_layout",
                    None,
                    &json!({
                        "layout": layout,
                        "values": parse_values(&values)?,
                        "scene": scene,
                        "duration_ms": duration,
                    }),
                )
                .await?;
            print_scene(&view);
        }
        SceneCmd::Arm { scene } => {
            let answer: Value = api.call("scene.preview.set", None, &json!({ "scene": scene })).await?;
            match answer["preview"]["name"].as_str() {
                Some(name) => println!("armed: {name}"),
                None => println!("preview cleared"),
            }
        }
        SceneCmd::Align { scene, edge, items } => {
            let view: Value = api
                .call("scene.item.align", None, &json!({ "scene": scene, "items": items, "edge": edge }))
                .await?;
            print_scene(&view);
        }
        SceneCmd::Grid { scene, cols, items } => {
            let view: Value = api
                .call(
                    "scene.item.arrange_grid",
                    None,
                    &json!({ "scene": scene, "items": items, "cols": cols }),
                )
                .await?;
            print_scene(&view);
        }
        SceneCmd::Undo | SceneCmd::Redo => {
            let method = if matches!(cmd, SceneCmd::Undo) { "scene.undo" } else { "scene.redo" };
            let step: Value = api.call(method, None, &()).await?;
            println!(
                "{}: {} record(s) changed, {} step(s) left to undo",
                method.trim_start_matches("scene."),
                step["patch"]["updated"].as_array().map(|a| a.len()).unwrap_or(0)
                    + step["patch"]["added"].as_array().map(|a| a.len()).unwrap_or(0)
                    + step["patch"]["removed"].as_array().map(|a| a.len()).unwrap_or(0),
                step["undo"].as_u64().unwrap_or(0)
            );
        }
        SceneCmd::Check { scene } => {
            let query: Vec<(&str, String)> =
                scene.into_iter().map(|s| ("scene", s)).collect();
            let report: Value = api.get("scene.validate", None, &query).await?;
            let findings = report["findings"].as_array().cloned().unwrap_or_default();
            if findings.is_empty() {
                println!("nothing to fix");
            }
            for f in findings {
                println!(
                    "{:<8} {:<22} {}",
                    f["severity"].as_str().unwrap_or("?"),
                    f["code"].as_str().unwrap_or("?"),
                    f["message"].as_str().unwrap_or("")
                );
            }
        }
        SceneCmd::Remove { scene, dry_run } => {
            let body: Value = api
                .call_with("scene.remove", None, &json!({ "scene": scene }), dry_run)
                .await?;
            if dry_run {
                for line in body["diff"].as_array().into_iter().flatten() {
                    println!("would {}", line.as_str().unwrap_or_default());
                }
            } else {
                println!("removed scene {}", body["removed"].as_str().unwrap_or(&scene));
            }
        }
        SceneCmd::CopyLayout { from, to, r#match } => {
            let layout: Value = api.get("scene.layout.copy", None, &[("scene", from)]).await?;
            let view: Value = api
                .call(
                    "scene.layout.paste",
                    None,
                    &json!({ "scene": to, "layout": layout, "match": r#match }),
                )
                .await?;
            print_scene(&view);
        }
    }
    Ok(())
}

/// A scene, the way an operator reads it: the name, then one line per item
/// saying what it shows and where it is.
fn print_scene(view: &Value) {
    println!(
        "{} ({}x{})",
        view["name"].as_str().unwrap_or("?"),
        view["canvas"]["width"].as_u64().unwrap_or(0),
        view["canvas"]["height"].as_u64().unwrap_or(0)
    );
    for g in view["geometry"].as_array().into_iter().flatten() {
        println!(
            "  {:<20} {:<10} {:>5},{:<5} {:>5}x{:<5} alpha {:.2}",
            g["path"].as_str().unwrap_or("?"),
            g["source"].as_str().unwrap_or(""),
            g["x"].as_f64().unwrap_or(0.0).round(),
            g["y"].as_f64().unwrap_or(0.0).round(),
            g["width"].as_f64().unwrap_or(0.0).round(),
            g["height"].as_f64().unwrap_or(0.0).round(),
            g["opacity"].as_f64().unwrap_or(1.0)
        );
    }
    for f in view["findings"].as_array().into_iter().flatten() {
        println!("  ! {} {}", f["code"].as_str().unwrap_or("?"), f["message"].as_str().unwrap_or(""));
    }
}

fn sources_of(scene: &Value) -> String {
    scene["sources"]
        .as_array()
        .map(|a| a.iter().filter_map(|v| v.as_str()).collect::<Vec<_>>().join(", "))
        .unwrap_or_default()
}

/// `a=cam1,b=cam2,inset=0.4` into a JSON object, with numbers as numbers.
fn parse_values(text: &str) -> Result<serde_json::Map<String, Value>> {
    let mut out = serde_json::Map::new();
    for pair in text.split(',').map(str::trim).filter(|p| !p.is_empty()) {
        let (key, value) = pair.split_once('=').with_context(|| {
            format!("{pair:?} is not a value. Write them as name=value, separated by commas, for example a=cam1,b=cam2,inset=0.4")
        })?;
        let value = value.trim();
        let parsed = match value.parse::<f64>() {
            Ok(n) => json!(n),
            Err(_) => json!(value),
        };
        out.insert(key.trim().to_string(), parsed);
    }
    Ok(out)
}

/// `1920x1080` or `96,880` into two numbers.
fn pair(text: &str, sep: char) -> Result<(f64, f64)> {
    let (a, b) = text.split_once(sep).with_context(|| {
        format!("{text:?} is not two numbers. Write it as A{sep}B, for example 960{sep}540")
    })?;
    let read = |v: &str| {
        v.trim()
            .parse::<f64>()
            .with_context(|| format!("{v:?} is not a number"))
    };
    Ok((read(a)?, read(b)?))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn api() -> Api {
        Api::new("http://mixer:8080/", None).unwrap()
    }

    /// `gmx ctl status` said black while a scene was on air, because it read
    /// only the source taken on its own.
    #[test]
    fn status_names_the_scene_on_air() {
        let some = |s: &str| Some(s.to_string());
        assert_eq!(on_air_words(&some("Studio cutout"), &None), "Studio cutout");
        assert_eq!(on_air_words(&some("Wide"), &some("cam-wide")), "Wide (the source cam-wide)");
        assert_eq!(on_air_words(&None, &some("cam-wide")), "cam-wide");
        assert_eq!(on_air_words(&None, &None), "black");
    }

    /// The CLI does not carry a path table of its own. Every command resolves
    /// through the same transform the server's router is built from, so a
    /// renamed method cannot leave the CLI pointing at a dead URL.
    #[test]
    fn every_command_resolves_through_the_shared_transform() {
        let api = api();
        let at = |method: &str, id: Option<&str>| {
            let (verb, url) = api.route(method, id).unwrap();
            format!("{verb} {url}")
        };
        assert_eq!(at("core.status", None), "GET http://mixer:8080/api/v1/core/status");
        assert_eq!(at("program.take", None), "POST http://mixer:8080/api/v1/program/take");
        assert_eq!(at("program.revert", None), "POST http://mixer:8080/api/v1/program/revert");
        assert_eq!(at("source.list", None), "GET http://mixer:8080/api/v1/sources");
        assert_eq!(at("source.add", None), "POST http://mixer:8080/api/v1/sources");
        assert_eq!(
            at("source.remove", Some("cam1")),
            "DELETE http://mixer:8080/api/v1/sources/cam1"
        );
        assert_eq!(
            at("output.reconnect", Some("yt")),
            "POST http://mixer:8080/api/v1/outputs/yt/reconnect"
        );
        assert_eq!(at("output.stop", Some("yt")), "POST http://mixer:8080/api/v1/outputs/yt/stop");
        assert_eq!(at("output.start", Some("yt")), "POST http://mixer:8080/api/v1/outputs/yt/start");
        assert_eq!(at("media.list", None), "GET http://mixer:8080/api/v1/media");
        // A trailing slash on the base must not double up.
        assert!(!at("core.info", None).contains("//api"));
    }

    /// Bodies are built from the api request types, so the JSON the CLI sends
    /// is the JSON the schema describes.
    #[test]
    fn bodies_come_from_the_api_types() {
        let take = TakeRequest {
            source: Some("cam1".into()),
            scene: None,
            transition: None,
            at_running_time_ms: Some(1500),
        };
        let v = serde_json::to_value(&take).unwrap();
        assert_eq!(v["source"], "cam1");
        assert_eq!(v["at_running_time_ms"], 1500);
        // Omitted rather than null, so the server's defaults apply.
        assert!(v.get("scene").is_none());

        let add = AddSourceRequest {
            id: None,
            name: Some("Camera 2".into()),
            uri: "rtmp://h/l/k".into(),
            kind: Some("web".into()),
            superimpose: Some("auto".into()),
            params: Default::default(),
        };
        let v = serde_json::to_value(&add).unwrap();
        assert!(v.get("id").is_none(), "a derived id is an absent key, not a null");
        assert_eq!(v["kind"], "web");
        assert_eq!(v["superimpose"], "auto");
    }

    #[test]
    fn an_id_with_awkward_characters_cannot_change_the_route() {
        assert_eq!(urlencode("cam-1"), "cam-1");
        assert_eq!(urlencode("../status"), "..%2Fstatus");
        assert_eq!(urlencode("a b"), "a%20b");
        assert_eq!(urlencode("clip.mp4"), "clip.mp4");
    }

    /// A refusal is read out of the one error shape, so the operator sees the
    /// mixer's own sentence and not an HTTP status code.
    #[test]
    fn a_refusal_shows_the_mixers_own_message() {
        let body = serde_json::json!({
            "error": {
                "code": -32004,
                "message": "there is no source 'cam9'. The sources: cam1, cam2. Use one of those.",
                "data": { "valid": ["cam1", "cam2"], "retryable": false }
            },
            "trace_id": "0af7651916cd43dd8448eb211c80319c"
        });
        let bad_request = reqwest::StatusCode::BAD_REQUEST;
        let message = refusal_message(&serde_json::to_string(&body).unwrap(), bad_request);
        assert!(message.contains("cam9"), "{message}");
        assert!(message.contains("cam1, cam2"), "{message}");

        // A legacy route answers plain text, and that has to survive too, or a
        // CLI pointed at an older mixer prints nothing useful.
        assert_eq!(
            refusal_message("  no such source cam9  ", bad_request),
            "no such source cam9"
        );
        // So does a body that is JSON but not an error envelope.
        assert_eq!(refusal_message("{\"ok\":true}", bad_request), "{\"ok\":true}");
        // Something that is not this mixer answers with no body at all, and
        // then naming the status and the port is the whole of what can be said.
        let nothing = refusal_message("", reqwest::StatusCode::NOT_FOUND);
        assert!(nothing.contains("404"), "{nothing}");
        assert!(nothing.contains("--url"), "{nothing}");
    }
}

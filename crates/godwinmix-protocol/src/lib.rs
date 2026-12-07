//! The public contract, in one place.
//!
//! Every request, response, event and status type the mixer carries lives
//! here with `serde` and `schemars` derives, beside the method table that
//! describes what can be called and the generator that turns both into
//! `protocol.json`, `protocol.md`, `core.api` and the MCP tool list.
//!
//! The point is that there is one source of truth. Before this module,
//! request shapes were private structs in control.rs, MCP input schemas were
//! written out by hand in mcp.rs, ctl.rs assembled bodies with `json!`, and
//! the README carried a table somebody maintained. Four descriptions of one
//! protocol drift; one description cannot.
//!
//! ```text
//!   types.rs        status and event records
//!   requests.rs     request and result bodies
//!   error.rs        the code table, one error shape
//!   action.rs       the button a refusal offers, in data.action
//!   backup.rs       a source's backup: on_loss, its state, its checks
//!   method.rs       the method table and the REST transform
//!   protocol.rs     protocol.json, protocol.md, core.api
//!   openapi.rs      openapi.json for the REST layer
//!   rpc.rs          JSON-RPC framing, subscriptions, frame headers
//!   scope.rs        tokens, scopes, confirmation, rehearsal
//!   setup.rs        pieces set up on first use: the browser, first party plugins
//!   page.rs         a web page source driven by hand: pointer, keys, navigation
//!   shows.rs        the station's show.* methods and events
//!   graphics.rs     graphic templates and their fields
//!   fx.rs           transitions and effects imported from packs
//!   gallery.rs      the graphics gallery: every designed asset, in one list
//!   health.rs       a show health and its alarms
//!   headend/        the headend: channels set up here, profiles, a feed scan, and a Flussonic import
//!   idempotency.rs  the 24 hour replay cache
//!   trace.rs        one trace id per call
//!   mcp_tools.rs    the tool list, generated, in two profiles
//!   plugin/         the plugin contract: manifest, handshake, SKILL.md, transcripts
//! ```
//!
//! Nothing here knows about GStreamer or about a server. The engine
//! (`godwinmix-core`) and the binary (`godwinmix`) both depend on this crate,
//! and so does anything outside the repository that speaks the protocol.
//!
//! See `README.md` beside this file for how another module adds a method.

pub mod accounts;
pub mod action;
pub mod backup;
pub mod buses;
pub mod destination;
pub mod devices;
pub mod rendition;
pub mod channels;
pub mod channel_feed;
pub mod channel_ingest;
pub mod channel_links;
pub mod error;
pub mod feeds;
pub mod fx;
pub mod gallery;
pub mod graphics;
pub mod guests;
pub mod headend;
pub mod health;
pub mod lut;
pub mod sfx;
pub mod idempotency;
pub mod machine;
pub mod media;
pub mod mcp_bindings;
pub mod mcp_schema;
pub mod mcp_tools;
pub mod method;
pub mod openapi;
pub mod output_error;
pub mod page;
pub mod plugin;
pub mod presence;
pub mod prompter;
pub mod replay;
pub mod protocol;
pub mod requests;
pub mod rpc;
pub mod scope;
pub mod setup;
pub mod shows;
pub mod trace;
pub mod transitions;
pub mod types;
pub mod ui_style;

pub use action::{ActionKind, Actionable, ErrorAction};
pub use error::{ErrorCode, RpcError};
pub use method::{MethodDef, Registry, Rest, Tier};
pub use requests::*;
pub use scope::{ConfirmPolicy, Profile, Scope, Token, Tokens};
pub use types::*;

/// What this build speaks.
pub const API_LEVEL: u32 = 1;

/// The oldest level this build still answers. A client that speaks level 1
/// works against every core from here on until this number moves.
pub const API_COMPATIBLE: u32 = 1;

/// No method blocks longer than this before it answers or hands back a task.
/// The tightest client default in the wild, so nothing here can time a client
/// out that used its own default.
pub const MAX_CALL_SECS: u64 = 5;

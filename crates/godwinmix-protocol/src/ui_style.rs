//! An operator's own stylesheet for the web UI, kept on the core.
//!
//! `ui.style.set` stores it, `ui.style.get` reads it back, and the page loads
//! it from `/custom.css` after the chosen theme, so it can override any
//! custom property a theme sets. Kept on the core rather than in one browser,
//! so every page on this install gets the same look.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// The largest stylesheet the core keeps: 64 KiB.
pub const MAX_STYLE_BYTES: usize = 64 * 1024;

/// Where the page loads the stylesheet from.
pub const STYLE_HREF: &str = "/custom.css";

/// `ui.style.set`.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct UiStyleSetRequest {
    /// The whole stylesheet. An empty one puts the theme back as it was.
    pub css: String,
}

/// What `ui.style.get` and `ui.style.set` answer.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct UiStyle {
    /// The stylesheet as kept, empty when there is none.
    pub css: String,
    pub bytes: usize,
    pub max_bytes: usize,
    /// Where the page loads it from.
    pub href: String,
    /// Changes each time it is set, so a page can ask for the new one past
    /// its cache: `/custom.css?v=<version>`.
    pub version: u64,
}

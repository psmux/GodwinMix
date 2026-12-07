//! `ui.style.get` and `ui.style.set`: an operator's own stylesheet for the
//! web UI, kept beside the config as `<stem>.style.css` so it follows the
//! install rather than one browser. `/custom.css` serves it; the page loads it
//! after the theme. Nothing reads the file until a page asks for it.

use std::path::PathBuf;
use std::time::UNIX_EPOCH;

use super::{body, handler};
use crate::control::call::Call;
use godwinmix_protocol::error::RpcError;
use godwinmix_protocol::method::{no_params, schema_of, MethodDef, Registry, Tier};
use godwinmix_protocol::scope::Scope;
use godwinmix_protocol::ui_style::{UiStyle, UiStyleSetRequest, MAX_STYLE_BYTES, STYLE_HREF};

pub fn register(reg: &mut Registry<Call>) {
    reg.register(
        MethodDef::new(
            "ui.style.get",
            Scope::Read,
            "The operator's own stylesheet for the web UI, applied after the theme on every \
             page of this install. Empty when there is none.",
            handler(|_call: Call, _| async move { body(blocking(read_style).await?) }),
        )
        .params(no_params)
        .result(schema_of::<UiStyle>)
        .tool(
            "get_ui_style",
            Tier::Search,
            "Read the custom CSS this mixer's web UI applies after its theme on every page, with its size and the most it may be. Empty when none is set.",
        ),
    );
    reg.register(
        MethodDef::new(
            "ui.style.set",
            Scope::Admin,
            "Keep a stylesheet for the web UI, applied after the chosen theme on every page of \
             this install: override the theme's custom properties (--accent, --bg and the rest) \
             or add rules. 64 KiB at most. An empty `css` removes it and the theme is as it was.",
            handler(|call: Call, params| async move {
                let req: UiStyleSetRequest = call.params(&params)?;
                body(blocking(move || write_style(&req.css)).await?)
            }),
        )
        .params(schema_of::<UiStyleSetRequest>)
        .result(schema_of::<UiStyle>)
        .tool(
            "set_ui_style",
            Tier::Search,
            "Restyle the mixer's web UI with custom CSS applied after its theme, for example \
             `:root { --accent: #e0a020; }`. An empty string puts the theme back.",
        ),
    );
}

/// Where the stylesheet is kept: `godwinmix.toml` keeps `godwinmix.style.css`.
pub fn style_path() -> PathBuf {
    super::presets::config_path().with_extension("style.css")
}

/// The stylesheet as kept, and when it was written, for `/custom.css`.
pub fn read_style() -> Result<UiStyle, RpcError> {
    let path = style_path();
    let css = match std::fs::read_to_string(&path) {
        Ok(css) => css,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => String::new(),
        Err(e) => return Err(RpcError::internal(format!("reading {}: {e}. Check the file can be read, or remove it.", path.display()))),
    };
    Ok(answer(css, version_of(&path)))
}

fn write_style(css: &str) -> Result<UiStyle, RpcError> {
    if css.len() > MAX_STYLE_BYTES {
        return Err(RpcError::invalid_params(format!(
            "the stylesheet is {} bytes and the most kept is {MAX_STYLE_BYTES}. Cut it down, or \
             keep the rules that change custom properties and drop the rest.",
            css.len()
        ))
        .with("bytes", css.len())
        .with("max_bytes", MAX_STYLE_BYTES));
    }
    if css.contains("</") {
        return Err(RpcError::invalid_params(
            "the stylesheet has `</` in it, which no CSS needs and which could end a <style> \
             element early. Take it out and set it again.",
        )
        .with("field", "css"));
    }
    let path = style_path();
    let wrote = if css.trim().is_empty() {
        match std::fs::remove_file(&path) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e),
            _ => Ok(()),
        }
    } else {
        let tmp = path.with_extension("style.css.tmp");
        std::fs::write(&tmp, css).and_then(|_| std::fs::rename(&tmp, &path))
    };
    wrote.map_err(|e| RpcError::internal(format!("writing {}: {e}. Check the folder can be written to.", path.display())))?;
    read_style()
}

fn answer(css: String, version: u64) -> UiStyle {
    UiStyle { bytes: css.len(), css, max_bytes: MAX_STYLE_BYTES, href: STYLE_HREF.to_string(), version }
}

fn version_of(path: &std::path::Path) -> u64 {
    std::fs::metadata(path)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map_or(0, |d| d.as_millis() as u64)
}

async fn blocking<T: Send + 'static>(work: impl FnOnce() -> Result<T, RpcError> + Send + 'static) -> Result<T, RpcError> {
    tokio::task::spawn_blocking(work)
        .await
        .map_err(|e| RpcError::internal(format!("the stylesheet work stopped: {e}")))?
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn too_big_or_tag_breaking_sheets_are_refused_before_anything_is_written() {
        let big = "a".repeat(MAX_STYLE_BYTES + 1);
        let e = write_style(&big).unwrap_err();
        assert!(e.message.contains("most kept"), "{}", e.message);
        let e = write_style("a{}</style><script>").unwrap_err();
        assert!(e.message.contains("</"), "{}", e.message);
    }

    #[test]
    fn the_sheet_sits_beside_the_config() {
        assert!(style_path().to_string_lossy().ends_with(".style.css"));
    }
}

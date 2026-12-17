//! A panel in its own window. The page asks with `godwinmix://panel-window?id=<panel id>`
//! and gets a window showing only that panel (`/?panel=<id>` on the same
//! core), which can go to another display, be resized, maximised or made full
//! screen. When it closes, the main window is told, and puts the panel back
//! where it was in its layout.

use std::collections::HashMap;
use std::sync::Mutex;

use tauri::{AppHandle, Manager, Url, WebviewUrl, WebviewWindowBuilder};
use tauri_plugin_window_state::{StateFlags, WindowExt};

use crate::Shell;

/// Window label to panel id, for the windows open now.
static OPEN: Mutex<Option<HashMap<String, String>>> = Mutex::new(None);

/// A window label from a panel id: letters, digits, `-` and `_` only.
pub fn label_for(id: &str) -> String {
    let safe: String = id.chars().map(|c| if c.is_ascii_alphanumeric() || c == '_' { c } else { '-' }).collect();
    format!("panel-{safe}")
}

/// The page that shows one panel and nothing else, with the token where the
/// seed script takes it from.
pub fn panel_url(base: &str, token: &str, id: &str) -> String {
    let id = crate::core_link::urlencode(id);
    if token.is_empty() {
        format!("{base}/?panel={id}")
    } else {
        format!("{base}/?panel={id}&token={}", crate::core_link::urlencode(token))
    }
}

pub fn open(app: &AppHandle, url: &Url) {
    let Some(id) = url.query_pairs().find(|(k, _)| k == "id").map(|(_, v)| v.into_owned()) else { return };
    if id.is_empty() || id.len() > 200 {
        return;
    }
    let name: String = url.query_pairs().find(|(k, _)| k == "title").map(|(_, v)| v.chars().filter(|c| !c.is_control()).take(80).collect()).unwrap_or_default();
    let label = label_for(&id);
    if let Some(window) = app.get_webview_window(&label) {
        let _ = window.unminimize();
        let _ = window.set_focus();
        return;
    }
    // Not from inside the navigation callback, where WebView2 cannot make a
    // second webview and the window sits at about:blank, and not from a worker
    // thread, which deadlocked against the window state plugin: queued for
    // the main thread's next turn, which is where `build_window` runs too.
    // Asked from a worker, because asked from the main thread it runs at once.
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        let handle = app.clone();
        let _ = app.run_on_main_thread(move || {
            if let Err(e) = build(&handle, &label, &id, &name) {
                eprintln!("[desktop] the panel {id} could not open in its own window: {e}");
                tell_main(&handle, &id);
            }
        });
    });
}

fn build(app: &AppHandle, label: &str, id: &str, name: &str) -> tauri::Result<()> {
    let target = app.state::<Shell>().target.lock().unwrap().clone();
    let Some(target) = target else { return Ok(()) };
    let url = Url::parse(&panel_url(&target.base, &target.token, id)).map_err(|e| tauri::Error::Anyhow(e.into()))?;
    // From the main window's config, as the programme output does: WebView2
    // refuses a second webview whose browser arguments differ.
    let mut config = app.config().app.windows[0].clone();
    config.label = label.into();
    config.url = WebviewUrl::External(url);
    config.title = if name.is_empty() { "GodwinMix panel".into() } else { format!("{name}: GodwinMix") };
    config.width = 900.0;
    config.height = 640.0;
    config.min_width = Some(320.0);
    config.min_height = Some(240.0);
    config.maximized = false;
    config.visible = false;
    let handle = app.clone();
    let own = label.to_string();
    let window = WebviewWindowBuilder::from_config(app, &config)?
        .user_agent(crate::USER_AGENT)
        .initialization_script(crate::ui::SEED_TOKEN)
        .on_navigation(move |url| on_navigation(&handle, &own, url))
        .build()?;
    // The menu bar belongs to the main window; this one shows the panel only.
    let _ = window.hide_menu();
    let _ = window.restore_state(StateFlags::POSITION | StateFlags::SIZE);
    let _ = window.restore_state(StateFlags::MAXIMIZED);
    window.show()?;
    OPEN.lock().unwrap().get_or_insert_with(HashMap::new).insert(label.to_string(), id.to_string());
    Ok(())
}

/// What the panel's own page may ask of the shell: its window full screen, or closed.
fn on_navigation(app: &AppHandle, label: &str, url: &Url) -> bool {
    if url.scheme() != "godwinmix" {
        return true;
    }
    let Some(window) = app.get_webview_window(label) else { return false };
    match url.host_str().unwrap_or("") {
        "fullscreen" => {
            let on = url.query_pairs().any(|(k, v)| k == "on" && v == "1");
            let _ = window.set_fullscreen(on);
        }
        "panel-close" => {
            let _ = window.close();
        }
        _ => {}
    }
    false
}

/// A panel window went away, however it was closed: the main window puts the panel back.
pub fn closed(app: &AppHandle, label: &str) {
    let id = OPEN.lock().unwrap().as_mut().and_then(|open| open.remove(label));
    if let Some(id) = id {
        tell_main(app, &id);
    }
}

/// Close every panel window, for the app going away. Their places stay in the
/// saved layout, so they open again next time.
pub fn close_all(app: &AppHandle) {
    let labels: Vec<String> = OPEN.lock().unwrap().as_mut().map(|open| open.drain().map(|(l, _)| l).collect()).unwrap_or_default();
    for label in labels {
        if let Some(window) = app.get_webview_window(&label) {
            let _ = window.destroy();
        }
    }
}

fn tell_main(app: &AppHandle, id: &str) {
    let Some(main) = app.get_webview_window("main") else { return };
    let Ok(detail) = serde_json::to_string(id) else { return };
    let _ = main.eval(&format!("window.dispatchEvent(new CustomEvent('gmx-panel-closed', {{ detail: {detail} }}))"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn labels_are_safe_and_urls_carry_the_panel() {
        assert_eq!(label_for("playout/panel"), "panel-playout-panel");
        assert_eq!(label_for("a b:c"), "panel-a-b-c");
        assert_eq!(panel_url("http://127.0.0.1:9", "", "core/audio"), "http://127.0.0.1:9/?panel=core%2Faudio");
        assert!(panel_url("http://127.0.0.1:9", "t k", "x").ends_with("&token=t%20k"));
    }
}

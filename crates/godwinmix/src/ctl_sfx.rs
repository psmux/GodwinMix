//! `gmx ctl sfx`: the sound pad, from a terminal.
//!
//! The `sfx.*` methods with the shapes a person types. Changing a pad's
//! gain, bus or key is `gmx ctl rpc sfx.set '{"name": "applause", "gain_db": -3}'`.

use super::ctl_rpc::call;
use super::Api;
use anyhow::Result;
use serde_json::{json, Value};

#[derive(Debug, Clone, clap::Subcommand)]
pub enum SfxCmd {
    /// Every pad, and the plays sounding now.
    List,
    /// Import a wav, mp3, ogg, flac or m4a file as a pad.
    Import {
        /// A path on the mixer's machine, or a name in the media library.
        path: String,
        #[arg(long)]
        label: Option<String>,
        #[arg(long)]
        name: Option<String>,
        #[arg(long, allow_hyphen_values = true)]
        gain_db: Option<f64>,
        /// Play it into this audio bus instead of the programme.
        #[arg(long)]
        bus: Option<String>,
    },
    /// Fire a pad once.
    Play {
        name: String,
        #[arg(long, allow_hyphen_values = true)]
        gain_db: Option<f64>,
        #[arg(long)]
        bus: Option<String>,
    },
    /// Stop every play of a pad, or with no name every pad sounding.
    Stop { name: Option<String> },
    /// Delete a pad and its file.
    Remove { name: String },
}

fn line(p: &Value) {
    let ms = p["duration_ms"].as_u64().map(|m| format!("{:.1}s", m as f64 / 1000.0)).unwrap_or_default();
    println!(
        "{:<20} {:<24} {:>6} dB {:>7} {:<10} {}",
        p["name"].as_str().unwrap_or(""),
        p["label"].as_str().unwrap_or(""),
        p["gain_db"].as_f64().unwrap_or(0.0),
        ms,
        p["bus"].as_str().unwrap_or("programme"),
        p["hotkey"].as_str().unwrap_or("")
    );
}

pub async fn run(api: &Api, cmd: SfxCmd) -> Result<()> {
    match cmd {
        SfxCmd::List => {
            let list = call(api, "sfx.list", json!({})).await?;
            list["pads"].as_array().into_iter().flatten().for_each(line);
            for p in list["playing"].as_array().into_iter().flatten() {
                println!("playing {} ({} ms)", p["id"].as_str().unwrap_or(""), p["duration_ms"]);
            }
        }
        SfxCmd::Import { path, label, name, gain_db, bus } => {
            let pad = call(api, "sfx.import", json!({ "path": path, "label": label, "name": name, "gain_db": gain_db, "bus": bus })).await?;
            line(&pad["pad"]);
        }
        SfxCmd::Play { name, gain_db, bus } => {
            let play = call(api, "sfx.play", json!({ "name": name, "gain_db": gain_db, "bus": bus })).await?;
            println!("playing {} ({} ms)", play["id"].as_str().unwrap_or(""), play["duration_ms"]);
        }
        SfxCmd::Stop { name } => {
            let stopped = call(api, "sfx.stop", json!({ "name": name })).await?;
            println!("stopped {}", stopped["stopped"]);
        }
        SfxCmd::Remove { name } => {
            call(api, "sfx.remove", json!({ "name": name })).await?;
            println!("removed {name}");
        }
    }
    Ok(())
}

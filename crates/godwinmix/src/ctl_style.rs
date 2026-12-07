//! `gmx ctl style` and `gmx ctl link`: the web UI's own stylesheet and a
//! channel's viewer links, with the shapes a person types. Both are thin over
//! `ui.style.*` and `channel.link.*`, the same methods the UI and MCP call.

use super::ctl_rpc::call;
use super::Api;
use anyhow::{Context, Result};
use serde_json::{json, Value};
use std::path::PathBuf;

#[derive(Debug, Clone, clap::Subcommand)]
pub enum StyleCmd {
    /// Print the stylesheet the web UI applies after its theme.
    Get,
    /// Keep a CSS file as the web UI's own stylesheet, for every page.
    Set { file: PathBuf },
    /// Remove it, so the theme is as it was.
    Reset,
}

#[derive(Debug, Clone, clap::Subcommand)]
pub enum LinkCmd {
    /// A channel's viewer links, shown or hidden.
    List { channel: String },
    /// Add a button viewers can click on the channel's watch page.
    Add {
        channel: String,
        label: String,
        /// An http:// or https:// address.
        url: String,
        /// Keep it hidden until `gmx ctl link show`.
        #[arg(long)]
        hidden: bool,
        /// Over the picture rather than below the player.
        #[arg(long)]
        over: bool,
    },
    /// Show a link to viewers.
    Show { channel: String, link: String },
    /// Hide a link from viewers without forgetting it.
    Hide { channel: String, link: String },
    /// Remove a link for good.
    Remove { channel: String, link: String },
}

pub async fn style(api: &Api, cmd: StyleCmd) -> Result<()> {
    let answer = match cmd {
        StyleCmd::Get => {
            let style = call(api, "ui.style.get", json!({})).await?;
            print!("{}", style["css"].as_str().unwrap_or(""));
            return Ok(());
        }
        StyleCmd::Set { file } => {
            let css = std::fs::read_to_string(&file).with_context(|| format!("reading {}", file.display()))?;
            call(api, "ui.style.set", json!({ "css": css })).await?
        }
        StyleCmd::Reset => call(api, "ui.style.set", json!({ "css": "" })).await?,
    };
    match answer["bytes"].as_u64().unwrap_or(0) {
        0 => println!("no stylesheet; the theme is as it was"),
        n => println!("kept {n} bytes; pages load it from {} after the theme", answer["href"].as_str().unwrap_or("/custom.css")),
    }
    Ok(())
}

pub async fn link(api: &Api, cmd: LinkCmd) -> Result<()> {
    let answer = match cmd {
        LinkCmd::List { channel } => call(api, "channel.link.list", json!({ "id": channel })).await?,
        LinkCmd::Add { channel, label, url, hidden, over } => {
            let place = if over { "over" } else { "below" };
            call(api, "channel.link.add", json!({ "id": channel, "label": label, "url": url, "shown": !hidden, "place": place })).await?
        }
        LinkCmd::Show { channel, link } => call(api, "channel.link.set", json!({ "id": channel, "link": link, "shown": true })).await?,
        LinkCmd::Hide { channel, link } => call(api, "channel.link.set", json!({ "id": channel, "link": link, "shown": false })).await?,
        LinkCmd::Remove { channel, link } => call(api, "channel.link.remove", json!({ "id": channel, "link": link })).await?,
    };
    print_links(&answer);
    Ok(())
}

fn print_links(answer: &Value) {
    let links = answer["links"].as_array().cloned().unwrap_or_default();
    if links.is_empty() {
        println!("no links on {}", answer["channel"].as_str().unwrap_or("this channel"));
    }
    for l in links {
        let shown = if l["shown"].as_bool() == Some(true) { "shown" } else { "hidden" };
        println!("{:<16} {:<7} {:<6} {:<24} {}", l["id"].as_str().unwrap_or(""), shown, l["place"].as_str().unwrap_or(""), l["label"].as_str().unwrap_or(""), l["url"].as_str().unwrap_or(""));
    }
}

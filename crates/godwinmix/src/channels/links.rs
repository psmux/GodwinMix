//! `channel.link.*`: the links a channel's viewers can click.
//!
//! Kept on the channel's record in `<stem>.channels.toml`. A change is saved
//! and announced as `event/channel.changed`; the listener is not told,
//! because a link changes nothing about who may publish.

use godwinmix_protocol::channel_links::{
    url_problem, ChannelLink, ChannelLinkAddRequest, ChannelLinkRemoveRequest, ChannelLinkSetRequest, ChannelLinks,
    MAX_LABEL, MAX_LINKS,
};
use godwinmix_protocol::error::RpcError;

use super::keys::{free, slug};
use super::store::Record;
use super::Channels;

impl Channels {
    /// `channel.link.list`.
    pub fn links(&self, channel: &str) -> Result<ChannelLinks, RpcError> {
        let records = self.records.lock();
        let r = records.iter().find(|r| r.id == channel).ok_or_else(|| missing(&records, channel))?;
        Ok(ChannelLinks { channel: r.id.clone(), links: r.links.clone() })
    }

    /// The links a viewer sees now, for the watch page. `None` for a channel
    /// that does not exist.
    pub fn shown_links(&self, channel: &str) -> Option<Vec<ChannelLink>> {
        let records = self.records.lock();
        let r = records.iter().find(|r| r.id == channel)?;
        Some(r.links.iter().filter(|l| l.shown).cloned().collect())
    }

    /// `channel.link.add`.
    pub fn link_add(&self, req: ChannelLinkAddRequest) -> Result<ChannelLinks, RpcError> {
        let label = check_label(&req.label)?;
        let url = check_url(&req.url)?;
        self.edit_links(&req.id, |links| {
            if links.len() >= MAX_LINKS {
                return Err(RpcError::invalid_params(format!(
                    "this channel has {MAX_LINKS} links already, the most it keeps. Remove one with \
                     channel.link.remove, or hide one with channel.link.set and shown false."
                ))
                .with("max", MAX_LINKS));
            }
            let base = match slug(&label) {
                s if s.is_empty() => "link".to_string(),
                s => s,
            };
            let id = free(&base, |id| links.iter().any(|l| l.id == id));
            links.push(ChannelLink { id, label, url, shown: req.shown.unwrap_or(true), place: req.place.unwrap_or_default() });
            Ok(())
        })
    }

    /// `channel.link.set`: only what is named moves.
    pub fn link_set(&self, req: ChannelLinkSetRequest) -> Result<ChannelLinks, RpcError> {
        let label = req.label.as_deref().map(check_label).transpose()?;
        let url = req.url.as_deref().map(check_url).transpose()?;
        self.edit_links(&req.id, |links| {
            let link = find(links, &req.link)?;
            if let Some(label) = label {
                link.label = label;
            }
            if let Some(url) = url {
                link.url = url;
            }
            link.shown = req.shown.unwrap_or(link.shown);
            link.place = req.place.unwrap_or(link.place);
            Ok(())
        })
    }

    /// `channel.link.remove`.
    pub fn link_remove(&self, req: ChannelLinkRemoveRequest) -> Result<ChannelLinks, RpcError> {
        self.edit_links(&req.id, |links| {
            find(links, &req.link)?;
            links.retain(|l| l.id != req.link);
            Ok(())
        })
    }

    /// Change one channel's links, save, and say so.
    fn edit_links(
        &self,
        channel: &str,
        edit: impl FnOnce(&mut Vec<ChannelLink>) -> Result<(), RpcError>,
    ) -> Result<ChannelLinks, RpcError> {
        let answer = {
            let mut records = self.records.lock();
            let at = records.iter().position(|r| r.id == channel).ok_or_else(|| missing(&records, channel))?;
            let record = &mut records[at];
            edit(&mut record.links)?;
            ChannelLinks { channel: record.id.clone(), links: record.links.clone() }
        };
        self.persist().map_err(|e| RpcError::internal(format!("saving the channels: {e:#}")))?;
        self.announce(channel);
        Ok(answer)
    }
}

fn missing(records: &[Record], channel: &str) -> RpcError {
    let ids: Vec<String> = records.iter().map(|r| r.id.clone()).collect();
    RpcError::not_found("channel", channel, &ids)
}

fn find<'a>(links: &'a mut [ChannelLink], id: &str) -> Result<&'a mut ChannelLink, RpcError> {
    let ids: Vec<String> = links.iter().map(|l| l.id.clone()).collect();
    links.iter_mut().find(|l| l.id == id).ok_or_else(|| RpcError::not_found("link", id, &ids))
}

fn check_label(raw: &str) -> Result<String, RpcError> {
    let label = raw.trim();
    if label.is_empty() || label.chars().count() > MAX_LABEL || label.chars().any(char::is_control) {
        return Err(RpcError::invalid_params(format!(
            "a link needs a label of 1 to {MAX_LABEL} characters on one line, such as Give online."
        ))
        .with("field", "label"));
    }
    Ok(label.to_string())
}

fn check_url(raw: &str) -> Result<String, RpcError> {
    let url = raw.trim();
    match url_problem(url) {
        None => Ok(url.to_string()),
        Some(why) => Err(RpcError::invalid_params(format!(
            "the address {why}. A link takes an http:// or https:// address only, such as \
             https://example.com/give."
        ))
        .with("field", "url")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_label_is_one_short_line() {
        assert_eq!(check_label("  Give online ").unwrap(), "Give online");
        assert!(check_label("").is_err());
        assert!(check_label("a\nb").is_err());
        assert!(check_label(&"x".repeat(MAX_LABEL + 1)).is_err());
    }

    #[test]
    fn a_script_address_is_refused_with_the_field_named() {
        let e = check_url("javascript:alert(1)").unwrap_err();
        assert!(e.message.contains("http://"), "{}", e.message);
        assert_eq!(check_url(" https://a.example/x ").unwrap(), "https://a.example/x");
    }
}

//! `[ingest.channel_names]`: the names the config gives channels, by
//! application name.
//!
//! A configured name is applied at start when it differs from the one the
//! config gave last time, so a person who renames the channel with
//! `channel.set` keeps their name until the config itself changes. The input
//! a channel's stream becomes takes its name from the channel.

use std::collections::BTreeMap;

use tracing::{info, warn};

use super::{Channels, Record};

/// Give every record the config names a new name from `names`. Answers
/// whether any changed.
pub(super) fn apply(records: &mut [Record], names: &BTreeMap<String, String>) -> bool {
    let mut changed = false;
    for r in records.iter_mut() {
        let Some(name) = names.get(&r.app).map(|n| n.trim()).filter(|n| !n.is_empty()) else { continue };
        if r.config_name.as_deref() == Some(name) {
            continue;
        }
        info!(channel = %r.id, name, "the config names this channel");
        r.name = name.to_string();
        r.config_name = Some(name.to_string());
        changed = true;
    }
    changed
}

impl Channels {
    pub(super) fn apply_config_names(&self) {
        let changed = apply(&mut self.records.lock(), &self.ports.ingest.channel_names);
        if changed {
            if let Err(e) = self.persist() {
                warn!(error = %format!("{e:#}"), "the configured channel names could not be saved; they are applied again at the next start");
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rec(app: &str, name: &str) -> Record {
        let mut r = super::super::default::record();
        r.id = app.into();
        r.app = app.into();
        r.name = name.into();
        r
    }

    #[test]
    fn the_config_names_a_channel_once_and_a_rename_holds_until_the_config_changes() {
        let names: BTreeMap<String, String> = [("live".to_string(), "Sunday service".to_string())].into();
        let mut records = vec![rec("live", "Live"), rec("other", "Other")];
        assert!(apply(&mut records, &names));
        assert_eq!(records[0].name, "Sunday service");
        assert_eq!(records[1].name, "Other", "a channel the table does not name keeps its name");

        // Renamed over the API: the same config does not undo it.
        records[0].name = "Evening".into();
        assert!(!apply(&mut records, &names));
        assert_eq!(records[0].name, "Evening");

        // The config gives it another name: that one wins.
        let names: BTreeMap<String, String> = [("live".to_string(), "Morning".to_string())].into();
        assert!(apply(&mut records, &names));
        assert_eq!(records[0].name, "Morning");

        // A blank name is no name.
        let names: BTreeMap<String, String> = [("other".to_string(), "  ".to_string())].into();
        assert!(!apply(&mut records, &names));
    }
}

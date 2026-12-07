//! The pads on disk: `sfx/pads.toml` beside the files it names, in the
//! library folder, so the pads stay with the install.
//!
//! Every function here reads or writes files, so a caller runs it on a
//! blocking worker, never on a streaming thread or the mixer loop.

use anyhow::{bail, Context, Result};
use godwinmix_protocol::sfx::{SfxImportRequest, SfxPad, SfxSetRequest, SFX_FORMATS, SFX_GAIN_RANGE};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// Where the pads live: `sfx/` in the library folder.
pub fn dir() -> PathBuf {
    crate::gallery::dir().join("sfx")
}

#[derive(Default, Serialize, Deserialize)]
struct PadsFile {
    #[serde(default, rename = "pad")]
    pads: Vec<SfxPad>,
}

fn index(dir: &Path) -> PathBuf {
    dir.join("pads.toml")
}

/// Every pad, in the order they were imported.
pub fn list(dir: &Path) -> Result<Vec<SfxPad>> {
    let path = index(dir);
    if !path.exists() {
        return Ok(Vec::new());
    }
    let text = std::fs::read_to_string(&path).with_context(|| format!("reading {}", path.display()))?;
    let file: PadsFile = toml::from_str(&text).with_context(|| format!("{} is not a pad list; fix or delete it", path.display()))?;
    Ok(file.pads)
}

fn save(dir: &Path, pads: Vec<SfxPad>) -> Result<()> {
    std::fs::create_dir_all(dir).with_context(|| format!("making {}", dir.display()))?;
    let text = toml::to_string_pretty(&PadsFile { pads })?;
    crate::config::edit::write_atomic(&index(dir), text.as_bytes())
}

/// One pad by name, with what to call instead when there is none.
pub fn find(dir: &Path, name: &str) -> Result<SfxPad> {
    let pads = list(dir)?;
    let known: Vec<String> = pads.iter().map(|p| p.name.clone()).collect();
    match pads.into_iter().find(|p| p.name == name) {
        Some(p) => Ok(p),
        None => bail!("there is no pad named {name:?}. The pads are {known:?}; sfx.list shows them, sfx.import adds one"),
    }
}

/// The file a pad plays.
pub fn file_of(dir: &Path, pad: &SfxPad) -> PathBuf {
    dir.join(&pad.file)
}

fn extension(path: &Path) -> Result<String> {
    let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
    if !SFX_FORMATS.contains(&ext.as_str()) {
        bail!("{} is not a sound file the pad takes. Give a {} file", path.display(), SFX_FORMATS.join(", "));
    }
    Ok(ext)
}

fn gain(db: f64) -> Result<f64> {
    let (lo, hi) = SFX_GAIN_RANGE;
    if !db.is_finite() || db < lo || db > hi {
        bail!("gain_db {db} is outside {lo} to {hi}");
    }
    Ok(db)
}

fn optional(text: Option<String>) -> Option<String> {
    text.map(|t| t.trim().to_string()).filter(|t| !t.is_empty())
}

/// Copy a sound file into the folder as a pad. A pad of the same name keeps
/// its place and gets the new file and whatever else is given.
pub fn import(dir: &Path, src: &Path, req: SfxImportRequest) -> Result<SfxPad> {
    let ext = extension(src)?;
    let stem = src.file_stem().and_then(|s| s.to_str()).unwrap_or("sound").to_string();
    let label = optional(req.label).unwrap_or_else(|| stem.replace(['-', '_'], " "));
    let name = crate::gallery::slug(req.name.as_deref().unwrap_or(&label));
    if name.is_empty() {
        bail!("{label:?} makes an empty name. Pass a name made of letters or digits");
    }
    std::fs::create_dir_all(dir).with_context(|| format!("making {}", dir.display()))?;
    let file = format!("{name}.{ext}");
    std::fs::copy(src, dir.join(&file)).with_context(|| format!("copying {} into {}", src.display(), dir.display()))?;
    let mut pads = list(dir)?;
    let old = pads.iter().position(|p| p.name == name);
    let mut pad = old.map(|i| pads[i].clone()).unwrap_or_default();
    if let Some(prev) = old.map(|i| pads[i].file.clone()).filter(|f| *f != file) {
        let _ = std::fs::remove_file(dir.join(prev));
    }
    pad.name = name;
    pad.label = label;
    pad.file = file;
    pad.duration_ms = None;
    if let Some(db) = req.gain_db {
        pad.gain_db = gain(db)?;
    }
    pad.bus = optional(req.bus).or(pad.bus);
    pad.hotkey = optional(req.hotkey).or(pad.hotkey);
    match old {
        Some(i) => pads[i] = pad.clone(),
        None => pads.push(pad.clone()),
    }
    save(dir, pads)?;
    Ok(pad)
}

/// Change a pad's label, gain, bus or key. An empty bus or key clears it.
pub fn set(dir: &Path, req: SfxSetRequest) -> Result<SfxPad> {
    let mut pads = list(dir)?;
    find(dir, &req.name)?;
    let pad = pads.iter_mut().find(|p| p.name == req.name).expect("found above");
    if let Some(label) = optional(req.label) {
        pad.label = label;
    }
    if let Some(db) = req.gain_db {
        pad.gain_db = gain(db)?;
    }
    if let Some(bus) = req.bus {
        pad.bus = optional(Some(bus));
    }
    if let Some(key) = req.hotkey {
        pad.hotkey = optional(Some(key));
    }
    let pad = pad.clone();
    save(dir, pads)?;
    Ok(pad)
}

/// Note how long a pad's file plays, once it has been read.
pub fn set_duration(dir: &Path, name: &str, ms: u64) -> Result<()> {
    let mut pads = list(dir)?;
    match pads.iter_mut().find(|p| p.name == name) {
        Some(p) if p.duration_ms != Some(ms) => p.duration_ms = Some(ms),
        _ => return Ok(()),
    }
    save(dir, pads)
}

/// Delete a pad and its file.
pub fn remove(dir: &Path, name: &str) -> Result<SfxPad> {
    let pad = find(dir, name)?;
    let pads = list(dir)?.into_iter().filter(|p| p.name != name).collect();
    save(dir, pads)?;
    let _ = std::fs::remove_file(file_of(dir, &pad));
    super::clip::forget(&file_of(dir, &pad));
    Ok(pad)
}

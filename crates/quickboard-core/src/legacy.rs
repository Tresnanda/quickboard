//! Data from before format v3 that core imports once: the v2 Clipboard
//! history and plaintext staged files (by the 2→3 migration), and the old
//! webviews' localStorage (by [`Core::import_legacy`], called once by the
//! v0.3.0 Tauri frontend).
//!
//! The localStorage export is a JSON object of raw localStorage strings by
//! key. Keys read: `qb_environments_v1`, `qb:appearance:v1`,
//! `qb_settings_v1`, `qb_profile_v1`, `qb_tray_v1`, `qb_tray_lanes_v1`,
//! `qb_tray_seen_v1`, `qb_onboarded_v1`, `qb_welcomed_v1`,
//! `qb_clipboard_img_seq_v1` and the older `qb_clipboard_v1` buffer. The
//! self-paste suppression keys (`qb_clipboard_suppress_v1`,
//! `qb_clipboard_img_suppress_v1`) are dropped: core never stores pasted
//! values. The import runs in one transaction, records its completion in
//! `meta`, and is ignored after that.

use std::collections::HashMap;
use std::io::Cursor;
use std::path::{Path, PathBuf};

use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::appearance::{self, Appearance, AppearancePatch, OwnerKind};
use crate::clips::{self, ClipData, ClipKind, NewClip};
use crate::crypto::{field, Binding};
use crate::events::Change;
use crate::failpoint;
use crate::fsutil::now_ms;
use crate::kv::{self, Flags, Profile, Settings};
use crate::seal::{owner, Sealer};
use crate::store::{sql, Store};
use crate::thumb::{png_thumbnail, THUMB_MAX};
use crate::tray::{self, EntryData, EntryKind, NewEntry};
use crate::Core;

const FILE_TABLE: &str = "legacy_file";

pub const KEY_ENVIRONMENTS: &str = "qb_environments_v1";
pub const KEY_APPEARANCE: &str = "qb:appearance:v1";
pub const KEY_SETTINGS: &str = "qb_settings_v1";
pub const KEY_PROFILE: &str = "qb_profile_v1";
pub const KEY_TRAY: &str = "qb_tray_v1";
pub const KEY_TRAY_LANES: &str = "qb_tray_lanes_v1";
pub const KEY_TRAY_SEEN: &str = "qb_tray_seen_v1";
pub const KEY_ONBOARDED: &str = "qb_onboarded_v1";
pub const KEY_WELCOMED: &str = "qb_welcomed_v1";
pub const KEY_IMG_SEQ: &str = "qb_clipboard_img_seq_v1";
pub const KEY_CLIPBOARD: &str = "qb_clipboard_v1";
pub const KEY_SUPPRESS: &str = "qb_clipboard_suppress_v1";
pub const KEY_IMG_SUPPRESS: &str = "qb_clipboard_img_suppress_v1";

/// Every localStorage key the import reads or retires. The frontend collects
/// these and clears them once core confirms.
pub const LEGACY_KEYS: [&str; 13] = [
    KEY_APPEARANCE,
    KEY_ENVIRONMENTS,
    KEY_SETTINGS,
    KEY_PROFILE,
    KEY_TRAY,
    KEY_TRAY_LANES,
    KEY_TRAY_SEEN,
    KEY_ONBOARDED,
    KEY_WELCOMED,
    KEY_IMG_SEQ,
    KEY_IMG_SUPPRESS,
    KEY_SUPPRESS,
    KEY_CLIPBOARD,
];

/// What the import did.
#[derive(Serialize, Clone, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct LegacyImport {
    /// False when an earlier import already ran (this call changed nothing).
    pub imported: bool,
    pub environments: usize,
    pub appearances: usize,
    pub tray_entries: usize,
    pub lanes: usize,
    pub clips: usize,
    /// Entries that could not be carried over (a Tray file whose bytes are
    /// gone, a reference to a deleted Item, malformed rows).
    pub skipped: usize,
}

// ---------------------------------------------------------------------------
// Clips (clips.enc and qb_clipboard_v1)
// ---------------------------------------------------------------------------

/// One clip of the old JSON buffer.
pub(crate) struct LegacyClip {
    id: Option<String>,
    kind: ClipKind,
    value: Option<String>,
    thumb: Option<String>,
    path: Option<String>,
    mime: Option<String>,
    label: Option<String>,
    is_url: Option<bool>,
    source_app: Option<String>,
    ts: Option<f64>,
}

fn s_field(v: &Value, k: &str) -> Option<String> {
    v.get(k).and_then(Value::as_str).map(str::to_string)
}

/// The entries of an old clip buffer (newest first); malformed ones skipped.
pub(crate) fn parse_clips(json: &str) -> Vec<LegacyClip> {
    let Ok(Value::Array(arr)) = serde_json::from_str::<Value>(json) else {
        return Vec::new();
    };
    arr.iter()
        .filter(|v| v.is_object())
        .filter_map(|v| {
            let kind = match v.get("kind").and_then(Value::as_str) {
                Some("image") => ClipKind::Image,
                Some("text") => ClipKind::Text,
                _ if v.get("value").is_some() => ClipKind::Text,
                _ => return None,
            };
            Some(LegacyClip {
                id: s_field(v, "id").filter(|s| !s.is_empty()),
                kind,
                value: s_field(v, "value"),
                thumb: s_field(v, "thumb"),
                path: s_field(v, "path"),
                mime: s_field(v, "mime"),
                label: s_field(v, "label").filter(|s| !s.is_empty()),
                is_url: v.get("isUrl").and_then(Value::as_bool),
                source_app: s_field(v, "sourceApp").filter(|s| !s.trim().is_empty()),
                ts: v.get("ts").and_then(Value::as_f64),
            })
        })
        .collect()
}

/// Turn an old clip into a v3 clip, writing its blobs. An image's bytes come
/// from `files` (imported legacy files) or its path; its thumbnail from the
/// old `data:` URL, or is made from the image.
pub(crate) fn prepare_clip(
    s: &Sealer,
    c: &LegacyClip,
    files: Option<&[LegacyFile]>,
    written: &mut Vec<String>,
) -> Result<NewClip, String> {
    let id =
        c.id.clone()
            .unwrap_or_else(|| uuid::Uuid::new_v4().to_string());
    let captured_at = c.ts.map(|t| (t * 1000.0) as i64).unwrap_or_else(now_ms);
    if c.kind == ClipKind::Text {
        let value = c.value.clone().unwrap_or_default();
        let is_url = c
            .is_url
            .unwrap_or_else(|| crate::clipboard::is_url(value.trim()));
        return Ok(NewClip {
            kind: ClipKind::Text,
            captured_at,
            bytes: value.len() as u64,
            data: ClipData {
                label: c
                    .label
                    .clone()
                    .unwrap_or_else(|| clips::label_for_clip_value(&value)),
                value: Some(value),
                is_url,
                source_app: c.source_app.clone(),
                ..Default::default()
            },
            blob_name: None,
            thumb_blob: None,
            id,
        });
    }
    let image = match c.path.as_deref() {
        Some(p) => read_legacy_bytes(s, files, p),
        None => None,
    };
    let thumb_url = c
        .thumb
        .as_deref()
        .and_then(|u| crate::files::parse_data_url(u).ok())
        .filter(|(_, b)| !b.is_empty())
        .map(|(m, b)| (m.to_string(), b));
    let (thumb_mime, thumb) = match thumb_url {
        Some((m, b)) => (Some(m), Some(b)),
        None => match image.as_deref().and_then(|i| png_thumbnail(i, THUMB_MAX)) {
            Some(t) => (Some("image/png".to_string()), Some(t)),
            None => (None, None),
        },
    };
    let (blob_name, thumb_blob, bytes) =
        clips::write_clip_blobs(s, &id, image.as_deref(), thumb.as_deref())?;
    written.extend(blob_name.iter().cloned());
    written.extend(thumb_blob.iter().cloned());
    Ok(NewClip {
        kind: ClipKind::Image,
        captured_at,
        bytes,
        data: ClipData {
            label: c.label.clone().unwrap_or_else(|| "Image".into()),
            source_app: c.source_app.clone(),
            mime: Some(c.mime.clone().unwrap_or_else(|| "image/png".into())),
            thumb_mime,
            ..Default::default()
        },
        blob_name,
        thumb_blob,
        id,
    })
}

// ---------------------------------------------------------------------------
// Legacy plaintext files (staged/, quickboard-clip/)
// ---------------------------------------------------------------------------

#[derive(Serialize, Deserialize, Clone)]
pub(crate) struct LegacyFileData {
    /// The absolute path the old webview referenced it by.
    pub path: String,
    pub filename: String,
    pub mime: String,
}

pub(crate) struct LegacyFile {
    pub id: String,
    pub data: LegacyFileData,
    pub blob_name: String,
}

fn file_owner(id: &str) -> String {
    owner(FILE_TABLE, id)
}

/// Every regular file under `roots`, recursively.
pub(crate) fn collect_files(roots: &[PathBuf]) -> Vec<PathBuf> {
    fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
        let Ok(entries) = std::fs::read_dir(dir) else {
            return;
        };
        for e in entries.flatten() {
            let p = e.path();
            match e.file_type() {
                Ok(t) if t.is_dir() => walk(&p, out),
                Ok(t) if t.is_file() => out.push(p),
                _ => {}
            }
        }
    }
    let mut out = Vec::new();
    for r in roots {
        walk(r, &mut out);
    }
    out.sort();
    out
}

/// Encrypt one plaintext legacy file as a blob (streamed).
pub(crate) fn prepare_file(s: &Sealer, path: &Path) -> Result<LegacyFile, String> {
    let id = uuid::Uuid::new_v4().to_string();
    let filename = path
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_else(|| "file".into());
    let mut src = std::fs::File::open(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let own = file_owner(&id);
    let (blob_name, _) = s.write_blob(&Binding::record(&own, field::BLOB), &mut src)?;
    Ok(LegacyFile {
        data: LegacyFileData {
            path: path.to_string_lossy().to_string(),
            mime: crate::mime::mime_guess_from_name(&filename),
            filename,
        },
        blob_name,
        id,
    })
}

pub(crate) fn insert_file(s: &Sealer, conn: &Connection, f: &LegacyFile) -> Result<(), String> {
    let ct = s.seal_json(&file_owner(&f.id), field::DATA, &f.data)?;
    conn.execute(
        "INSERT INTO legacy_files (id, data, blob_name) VALUES (?1, ?2, ?3)",
        params![f.id, ct, f.blob_name],
    )
    .map_err(sql)?;
    Ok(())
}

fn load_files(s: &Sealer, conn: &Connection) -> Result<Vec<LegacyFile>, String> {
    let mut stmt = conn
        .prepare("SELECT id, data, blob_name FROM legacy_files")
        .map_err(sql)?;
    let rows = stmt
        .query_map([], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, Vec<u8>>(1)?,
                r.get::<_, String>(2)?,
            ))
        })
        .map_err(sql)?;
    let mut out = Vec::new();
    for row in rows {
        let (id, ct, blob_name) = row.map_err(sql)?;
        out.push(LegacyFile {
            data: s.open_json(&file_owner(&id), field::DATA, &ct)?,
            id,
            blob_name,
        });
    }
    Ok(out)
}

/// The bytes the old webview knew by `path`: an imported legacy file, or the
/// file itself if it is still on disk.
fn read_legacy_bytes(s: &Sealer, files: Option<&[LegacyFile]>, path: &str) -> Option<Vec<u8>> {
    if let Some(f) = files.and_then(|fs| fs.iter().find(|f| f.data.path == path)) {
        let own = file_owner(&f.id);
        return s
            .read_blob(&f.blob_name, &Binding::record(&own, field::BLOB))
            .ok();
    }
    std::fs::read(path).ok()
}

// ---------------------------------------------------------------------------
// The localStorage import
// ---------------------------------------------------------------------------

fn parse<T: for<'de> Deserialize<'de>>(raw: Option<&str>) -> Option<T> {
    raw.and_then(|r| serde_json::from_str(r).ok())
}

fn truthy(raw: Option<&str>) -> bool {
    raw.map(|r| !r.trim().is_empty() && r.trim() != "0" && r.trim() != "false")
        .unwrap_or(false)
}

/// One old Tray entry.
#[derive(Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
struct OldEntry {
    kind: String,
    label: String,
    item_id: Option<String>,
    value: Option<String>,
    path: Option<String>,
    mime: Option<String>,
    is_url: bool,
    lane: Option<String>,
    transient: bool,
}

/// One old appearance record.
#[derive(Deserialize, Default)]
#[serde(default)]
struct OldAppearance {
    tint: Option<String>,
    icon: Option<String>,
    #[serde(rename = "type")]
    content_type: Option<String>,
    cover: Option<String>,
}

impl OldAppearance {
    fn fields(&self) -> Appearance {
        Appearance {
            tint: self.tint.clone(),
            icon: self.icon.clone(),
            content_type: self.content_type.clone(),
            ..Default::default()
        }
    }
}

impl Store {
    fn import_done(&self) -> Result<bool, String> {
        let at: Option<i64> = self
            .conn
            .query_row("SELECT legacy_import_at FROM meta WHERE id=1", [], |r| {
                r.get(0)
            })
            .map_err(sql)?;
        Ok(at.is_some())
    }

    /// See [`Core::import_legacy`]. Returns the report and the blobs to
    /// delete after the commit.
    fn import_legacy(
        &self,
        raw: &HashMap<String, String>,
    ) -> Result<(LegacyImport, Vec<String>), String> {
        if self.import_done()? {
            return Ok((LegacyImport::default(), Vec::new()));
        }
        let get = |k: &str| raw.get(k).map(String::as_str);
        let mut report = LegacyImport {
            imported: true,
            ..Default::default()
        };
        let files = load_files(&self.s, &self.conn)?;
        let mut written: Vec<String> = Vec::new();

        // Prepare every blob before the transaction.
        let appearance: HashMap<String, Value> = parse(get(KEY_APPEARANCE)).unwrap_or_default();
        let categories = self.categories(&self.conn)?;
        let mut covers: Vec<(String, String, String)> = Vec::new(); // (category id, blob, mime)
        let mut entries: Vec<NewEntry> = Vec::new();
        let mut new_clips: Vec<NewClip> = Vec::new();
        let prep = (|| -> Result<(), String> {
            for (key, v) in &appearance {
                let Some(name) = key.strip_prefix("cat:") else {
                    continue;
                };
                let Ok(a) = serde_json::from_value::<OldAppearance>(v.clone()) else {
                    continue;
                };
                let Some(url) = a.cover.as_deref() else {
                    continue;
                };
                let Ok((mime, bytes)) = crate::files::parse_data_url(url) else {
                    continue;
                };
                let mime = if mime.is_empty() { "image/png" } else { mime };
                for c in categories.iter().filter(|c| c.name == name) {
                    let (blob, mime) = appearance::write_cover_blob(&self.s, mime, &bytes)?;
                    written.push(blob.clone());
                    covers.push((c.id.clone(), blob, mime));
                }
            }

            let old_tray: Vec<Value> = parse(get(KEY_TRAY)).unwrap_or_default();
            for v in old_tray {
                let Ok(e) = serde_json::from_value::<OldEntry>(v) else {
                    report.skipped += 1;
                    continue;
                };
                if e.transient {
                    continue;
                }
                let id = uuid::Uuid::new_v4().to_string();
                let mut ne = NewEntry {
                    id: id.clone(),
                    kind: EntryKind::Text,
                    item_id: None,
                    lane: e.lane.clone(),
                    transient: false,
                    data: EntryData {
                        label: e.label.clone(),
                        is_url: e.is_url,
                        ..Default::default()
                    },
                    blob_name: None,
                    size: None,
                };
                match e.kind.as_str() {
                    "item" => {
                        let live = e.item_id.as_deref().is_some_and(|i| self.row(i).is_ok());
                        if !live {
                            report.skipped += 1;
                            continue;
                        }
                        ne.kind = EntryKind::Item;
                        ne.item_id = e.item_id.clone();
                    }
                    "file" => {
                        let Some(bytes) = e
                            .path
                            .as_deref()
                            .and_then(|p| read_legacy_bytes(&self.s, Some(&files), p))
                        else {
                            report.skipped += 1;
                            continue;
                        };
                        let filename = e
                            .path
                            .as_deref()
                            .and_then(|p| Path::new(p).file_name())
                            .map(|n| n.to_string_lossy().to_string())
                            .unwrap_or_else(|| e.label.clone());
                        let own = tray::entry_owner(&id);
                        let (blob, size) = self
                            .s
                            .write_blob(&tray::file_binding(&own), &mut Cursor::new(bytes))?;
                        written.push(blob.clone());
                        ne.kind = EntryKind::File;
                        ne.blob_name = Some(blob);
                        ne.size = Some(size);
                        ne.data.mime = e.mime.clone();
                        ne.data.filename = Some(filename);
                    }
                    _ => ne.data.value = Some(e.value.clone().unwrap_or_default()),
                }
                entries.push(ne);
            }

            let existing: std::collections::HashSet<String> = {
                let mut stmt = self.conn.prepare("SELECT id FROM clips").map_err(sql)?;
                let rows = stmt.query_map([], |r| r.get::<_, String>(0)).map_err(sql)?;
                rows.collect::<Result<_, _>>().map_err(sql)?
            };
            for c in parse_clips(get(KEY_CLIPBOARD).unwrap_or("[]")) {
                if c.id.as_ref().is_some_and(|i| existing.contains(i)) {
                    continue;
                }
                new_clips.push(prepare_clip(&self.s, &c, Some(&files), &mut written)?);
            }
            Ok(())
        })();
        if let Err(e) = prep {
            self.s.delete_blobs(written.iter());
            return Err(e);
        }

        let res = (|| -> Result<Vec<String>, String> {
            let tx = self.conn.unchecked_transaction().map_err(sql)?;

            // Environments the user created, in their order, first.
            let names: Vec<String> = parse(get(KEY_ENVIRONMENTS)).unwrap_or_default();
            let mut order = Vec::new();
            for n in names.iter().map(|n| n.trim()).filter(|n| !n.is_empty()) {
                let lower = n.to_lowercase();
                let id = match self
                    .environments(&tx)?
                    .into_iter()
                    .find(|e| e.name.to_lowercase() == lower)
                {
                    Some(e) => e.id,
                    None => {
                        report.environments += 1;
                        self.ensure_env(&tx, n)?
                    }
                };
                if !order.contains(&id) {
                    order.push(id);
                }
            }
            self.order_environments(&tx, &order)?;

            // Appearance: Items by id, Categories (every Category of that
            // name, in any Environment) and Environments by name.
            let envs = self.environments(&tx)?;
            for (key, v) in &appearance {
                let Ok(a) = serde_json::from_value::<OldAppearance>(v.clone()) else {
                    report.skipped += 1;
                    continue;
                };
                let patch = AppearancePatch::from_set(&a.fields());
                let targets: Vec<(OwnerKind, String)> = if let Some(name) = key.strip_prefix("env:")
                {
                    envs.iter()
                        .find(|e| e.name == name)
                        .or_else(|| {
                            envs.iter()
                                .find(|e| e.name.to_lowercase() == name.to_lowercase())
                        })
                        .map(|e| vec![(OwnerKind::Environment, e.id.clone())])
                        .unwrap_or_default()
                } else if let Some(name) = key.strip_prefix("cat:") {
                    categories
                        .iter()
                        .filter(|c| c.name == name)
                        .map(|c| (OwnerKind::Category, c.id.clone()))
                        .collect()
                } else if self.row(key).is_ok() {
                    vec![(OwnerKind::Item, key.clone())]
                } else {
                    Vec::new()
                };
                if targets.is_empty() {
                    report.skipped += 1;
                }
                for (kind, id) in targets {
                    appearance::patch(&self.s, &tx, kind, &id, &patch)?;
                    report.appearances += 1;
                }
            }
            for (cat, blob, mime) in &covers {
                appearance::put_cover(
                    &self.s,
                    &tx,
                    OwnerKind::Category,
                    cat,
                    Some((blob.clone(), mime.clone())),
                )?;
            }

            // Settings, profile, flags, image numbering.
            if let Some(v) = parse::<Value>(get(KEY_SETTINGS)) {
                kv::put(
                    &self.s,
                    &tx,
                    kv::SETTINGS,
                    &kv::merge_lenient::<Settings>(&v),
                )?;
            }
            if let Some(v) = parse::<Value>(get(KEY_PROFILE)) {
                kv::put(&self.s, &tx, kv::PROFILE, &kv::merge_lenient::<Profile>(&v))?;
            }
            let mut flags: Flags = kv::get(&self.s, &tx, kv::FLAGS)?;
            flags.onboarded |= truthy(get(KEY_ONBOARDED));
            flags.welcomed |= truthy(get(KEY_WELCOMED));
            flags.tray_seen |= truthy(get(KEY_TRAY_SEEN));
            kv::put(&self.s, &tx, kv::FLAGS, &flags)?;
            if let Some(n) = get(KEY_IMG_SEQ).and_then(|r| r.trim().parse::<f64>().ok()) {
                let cur: u64 = kv::get(&self.s, &tx, kv::IMAGE_SEQ)?;
                kv::put(&self.s, &tx, kv::IMAGE_SEQ, &cur.max(n.max(0.0) as u64))?;
            }

            // Tray lanes (in order), then entries.
            let lanes: Vec<String> = parse(get(KEY_TRAY_LANES)).unwrap_or_default();
            for l in lanes.iter().map(|l| l.trim()).filter(|l| !l.is_empty()) {
                tray::ensure_lane(&self.s, &tx, l)?;
                report.lanes += 1;
            }
            for e in &entries {
                tray::insert_entry(&self.s, &tx, e)?;
                report.tray_entries += 1;
            }

            // Clips, then renumber the ring by capture time.
            for c in &new_clips {
                clips::insert_clip(&self.s, &tx, c, 0)?;
                report.clips += 1;
            }
            tx.execute_batch(
                "UPDATE clips SET seq = (SELECT COUNT(*) FROM clips c2 \
                 WHERE (c2.captured_at, c2.seq, c2.id) <= (clips.captured_at, clips.seq, clips.id));",
            )
            .map_err(sql)?;
            let mut gone = clips::trim(&tx, clips::ClipLimits::default())?;

            failpoint::hit(failpoint::IMPORT_MID).map_err(|e| e.to_string())?;
            tx.execute("UPDATE meta SET legacy_import_at=?1 WHERE id=1", [now_ms()])
                .map_err(sql)?;
            gone.extend(files.iter().map(|f| f.blob_name.clone()));
            tx.execute("DELETE FROM legacy_files", []).map_err(sql)?;
            tx.commit().map_err(sql)?;
            Ok(gone)
        })();
        match res {
            Ok(gone) => Ok((report, gone)),
            Err(e) => {
                self.s.delete_blobs(written.iter());
                Err(e)
            }
        }
    }
}

impl Core {
    /// Import the old webviews' localStorage, once. `json` is an object of
    /// raw localStorage strings by key (see [`LEGACY_KEYS`]); missing keys
    /// are fine. Everything lands in one transaction; completion is recorded
    /// in `meta` and every later call returns `imported: false` and changes
    /// nothing. On error nothing changed and a later call may retry.
    pub fn import_legacy(&self, json: &str) -> Result<LegacyImport, String> {
        let input: serde_json::Map<String, Value> =
            serde_json::from_str(json).map_err(|e| format!("bad import payload: {e}"))?;
        let raw: HashMap<String, String> = input
            .into_iter()
            .filter_map(|(k, v)| match v {
                Value::String(s) => Some((k, s)),
                _ => None,
            })
            .collect();
        let report = {
            let store = self.store();
            let (report, gone) = store.import_legacy(&raw)?;
            store.s.delete_blobs(gone.iter());
            report
        };
        if report.imported {
            let s = self.settings()?;
            self.history_on
                .store(s.clipboard_history, std::sync::atomic::Ordering::Relaxed);
            for c in [
                Change::Taxonomy,
                Change::Items { ids: Vec::new() },
                Change::Appearance,
                Change::Clips,
                Change::Tray,
                Change::Settings,
            ] {
                self.emit(c);
            }
        }
        Ok(report)
    }

    /// Whether the one-time legacy import has run.
    pub fn legacy_import_done(&self) -> Result<bool, String> {
        self.store().import_done()
    }
}

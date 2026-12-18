//! Clipboard history: one ring of clips owned by core (format v3).
//!
//! Each clip is a `clips` row: plaintext id, kind, order (`seq`), capture time
//! and size; the value, label, source app and mime are one JSON ciphertext
//! sealed to `clip:<id>`. An image clip keeps its PNG and its thumbnail as
//! encrypted blobs bound to the same owner. The ring is bounded by count and
//! by bytes; the oldest clips fall off.
//!
//! Capture is driven through the [`Pasteboard`] trait: the app polls
//! [`Core::poll_clipboard`]; every pasteboard write Quickboard makes goes
//! through core, which records the resulting change number so the poll skips
//! it. No written value is ever stored for that.
//!
//! Removing clips marks them `removed_at` (so Undo can restore them); removed
//! rows and their blobs are purged a few minutes later and at every open.

use std::collections::VecDeque;
use std::io::Cursor;

use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};

use crate::crypto::{field, Binding};
use crate::fsutil::now_ms;
use crate::platform::{Capture, ChangeCount, Pasteboard};
use crate::seal::{owner, Sealer};
use crate::store::{sql, Store};
use crate::thumb::{png_thumbnail, THUMB_MAX};
use crate::{events::Change, kv, Core};

pub(crate) const TABLE: &str = "clip";

/// How long a removed clip or Tray entry stays restorable before it is purged.
pub(crate) const UNDO_WINDOW_MS: i64 = 5 * 60 * 1000;

/// The ring's bounds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ClipLimits {
    /// Most clips kept.
    pub max_count: usize,
    /// Most bytes kept: text length plus image and thumbnail sizes. A single
    /// copy larger than this is not recorded.
    pub max_bytes: u64,
}

impl Default for ClipLimits {
    fn default() -> Self {
        ClipLimits {
            max_count: 100,
            max_bytes: 64 * 1024 * 1024,
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum ClipKind {
    Text,
    Image,
}

impl ClipKind {
    fn as_str(self) -> &'static str {
        match self {
            ClipKind::Text => "text",
            ClipKind::Image => "image",
        }
    }
}

/// One clip as listed (no image bytes).
#[derive(Serialize, Clone, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Clip {
    pub id: String,
    pub kind: ClipKind,
    pub label: String,
    /// Text clips: the copied text.
    pub value: Option<String>,
    pub is_url: bool,
    pub source_app: Option<String>,
    /// Image clips: the image's mime.
    pub mime: Option<String>,
    /// Milliseconds since the Unix epoch.
    pub captured_at: i64,
    /// Whether the full image is stored (old clips may only have a thumbnail).
    pub has_image: bool,
    pub has_thumb: bool,
}

/// The sealed payload of a clip row.
#[derive(Serialize, Deserialize, Clone, Default)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ClipData {
    #[serde(default)]
    pub value: Option<String>,
    #[serde(default)]
    pub label: String,
    #[serde(default)]
    pub is_url: bool,
    #[serde(default)]
    pub source_app: Option<String>,
    #[serde(default)]
    pub mime: Option<String>,
    #[serde(default)]
    pub thumb_mime: Option<String>,
}

/// A clip ready to insert; its blobs are already written.
pub(crate) struct NewClip {
    pub id: String,
    pub kind: ClipKind,
    pub captured_at: i64,
    pub bytes: u64,
    pub data: ClipData,
    pub blob_name: Option<String>,
    pub thumb_blob: Option<String>,
}

pub(crate) fn clip_owner(id: &str) -> String {
    owner(TABLE, id)
}

pub(crate) fn image_binding(owner: &str) -> Binding<'_> {
    Binding::record(owner, field::BLOB)
}

pub(crate) fn thumb_binding(owner: &str) -> Binding<'_> {
    Binding::record(owner, field::THUMB)
}

/// The label a text clip gets: a link's host (without `www.`), else the
/// first non-empty line, trimmed and capped at 60 characters, else "Copied".
pub fn label_for_clip_value(value: &str) -> String {
    let first = value
        .lines()
        .map(str::trim)
        .find(|l| !l.is_empty())
        .unwrap_or("");
    let lower = first.to_ascii_lowercase();
    if lower.starts_with("http://") || lower.starts_with("https://") {
        let rest = &first[first.find("://").map(|i| i + 3).unwrap_or(0)..];
        let authority = rest.split(['/', '?', '#']).next().unwrap_or("");
        let hostport = authority.rsplit('@').next().unwrap_or("");
        let host = if hostport.starts_with('[') {
            hostport
                .split(']')
                .next()
                .map(|h| format!("{h}]"))
                .unwrap_or_default()
        } else {
            hostport.split(':').next().unwrap_or("").to_string()
        };
        let host = host.to_lowercase();
        let host = host.strip_prefix("www.").unwrap_or(&host);
        return if host.is_empty() {
            "Link".to_string()
        } else {
            host.to_string()
        };
    }
    let label: String = first.chars().take(60).collect();
    if label.is_empty() {
        "Copied".to_string()
    } else {
        label
    }
}

/// Write a clip's image and thumbnail blobs; returns `(image, thumb, bytes)`.
/// On failure nothing is left behind.
pub(crate) fn write_clip_blobs(
    s: &Sealer,
    id: &str,
    image: Option<&[u8]>,
    thumb: Option<&[u8]>,
) -> Result<(Option<String>, Option<String>, u64), String> {
    let own = clip_owner(id);
    let mut bytes = 0;
    let image_blob = match image {
        Some(b) => {
            let (n, size) = s.write_blob(&image_binding(&own), &mut Cursor::new(b))?;
            bytes += size;
            Some(n)
        }
        None => None,
    };
    let thumb_blob = match thumb {
        Some(b) => match s.write_blob(&thumb_binding(&own), &mut Cursor::new(b)) {
            Ok((n, size)) => {
                bytes += size;
                Some(n)
            }
            Err(e) => {
                s.delete_blobs(image_blob.iter());
                return Err(e);
            }
        },
        None => None,
    };
    Ok((image_blob, thumb_blob, bytes))
}

pub(crate) fn insert_clip(
    s: &Sealer,
    conn: &Connection,
    c: &NewClip,
    seq: i64,
) -> Result<(), String> {
    let ct = s.seal_json(&clip_owner(&c.id), field::DATA, &c.data)?;
    conn.execute(
        "INSERT INTO clips (id, kind, seq, captured_at, bytes, data, blob_name, thumb_blob) \
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
        params![
            c.id,
            c.kind.as_str(),
            seq,
            c.captured_at,
            c.bytes as i64,
            ct,
            c.blob_name,
            c.thumb_blob
        ],
    )
    .map_err(sql)?;
    Ok(())
}

pub(crate) fn next_seq(conn: &Connection) -> Result<i64, String> {
    conn.query_row("SELECT COALESCE(MAX(seq), 0) + 1 FROM clips", [], |r| {
        r.get(0)
    })
    .map_err(sql)
}

/// Hard-delete clips and Tray entries removed before `before` (ms); returns
/// their blobs, to delete after commit.
pub(crate) fn purge_removed(conn: &Connection, before: i64) -> Result<Vec<String>, String> {
    let mut gone = Vec::new();
    for q in [
        "SELECT blob_name FROM clips WHERE removed_at IS NOT NULL AND removed_at < ?1 AND blob_name IS NOT NULL",
        "SELECT thumb_blob FROM clips WHERE removed_at IS NOT NULL AND removed_at < ?1 AND thumb_blob IS NOT NULL",
        "SELECT blob_name FROM tray_entries WHERE removed_at IS NOT NULL AND removed_at < ?1 AND blob_name IS NOT NULL",
    ] {
        let mut stmt = conn.prepare(q).map_err(sql)?;
        let rows = stmt.query_map([before], |r| r.get::<_, String>(0)).map_err(sql)?;
        for r in rows {
            gone.push(r.map_err(sql)?);
        }
    }
    conn.execute(
        "DELETE FROM clips WHERE removed_at IS NOT NULL AND removed_at < ?1",
        [before],
    )
    .map_err(sql)?;
    conn.execute(
        "DELETE FROM tray_entries WHERE removed_at IS NOT NULL AND removed_at < ?1",
        [before],
    )
    .map_err(sql)?;
    Ok(gone)
}

/// Drop the oldest live clips beyond `limits`; returns their blobs.
pub(crate) fn trim(conn: &Connection, limits: ClipLimits) -> Result<Vec<String>, String> {
    let mut stmt = conn
        .prepare(
            "SELECT id, bytes, blob_name, thumb_blob FROM clips WHERE removed_at IS NULL \
             ORDER BY seq DESC",
        )
        .map_err(sql)?;
    let rows: Vec<(String, i64, Option<String>, Option<String>)> = stmt
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)))
        .map_err(sql)?
        .collect::<Result<_, _>>()
        .map_err(sql)?;
    let (mut n, mut total, mut full) = (0usize, 0u64, false);
    let mut gone = Vec::new();
    for (id, bytes, blob, thumb) in rows {
        let bytes = bytes.max(0) as u64;
        // Strictly oldest-out: once one clip doesn't fit, every older one goes.
        full = full || n >= limits.max_count || total + bytes > limits.max_bytes;
        if !full {
            n += 1;
            total += bytes;
            continue;
        }
        conn.execute("DELETE FROM clips WHERE id=?1", [&id])
            .map_err(sql)?;
        gone.extend(blob);
        gone.extend(thumb);
    }
    Ok(gone)
}

/// `(kind, data, blob, thumb)` of a clip row.
type ClipRow = (String, Vec<u8>, Option<String>, Option<String>);
/// `(id, kind, data, blob, bytes)` of the newest clip.
type HeadRow = (String, String, Vec<u8>, Option<String>, i64);

struct Head {
    id: String,
    kind: ClipKind,
    data: ClipData,
    blob_name: Option<String>,
    bytes: i64,
}

impl Store {
    fn clip_row(
        &self,
        id: &str,
    ) -> Result<(ClipKind, ClipData, Option<String>, Option<String>), String> {
        let row: Option<ClipRow> = self
            .conn
            .query_row(
                "SELECT kind, data, blob_name, thumb_blob FROM clips WHERE id=?1 AND removed_at IS NULL",
                [id],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
            )
            .optional()
            .map_err(sql)?;
        let (kind, ct, blob, thumb) = row.ok_or_else(|| format!("clip {id} not found"))?;
        let kind = if kind == "image" {
            ClipKind::Image
        } else {
            ClipKind::Text
        };
        let data = self.s.open_json(&clip_owner(id), field::DATA, &ct)?;
        Ok((kind, data, blob, thumb))
    }

    fn head_clip(&self) -> Result<Option<Head>, String> {
        let row: Option<HeadRow> = self
            .conn
            .query_row(
                "SELECT id, kind, data, blob_name, bytes FROM clips WHERE removed_at IS NULL \
                 ORDER BY seq DESC LIMIT 1",
                [],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?)),
            )
            .optional()
            .map_err(sql)?;
        let Some((id, kind, ct, blob_name, bytes)) = row else {
            return Ok(None);
        };
        let data = self.s.open_json(&clip_owner(&id), field::DATA, &ct)?;
        Ok(Some(Head {
            kind: if kind == "image" {
                ClipKind::Image
            } else {
                ClipKind::Text
            },
            id,
            data,
            blob_name,
            bytes,
        }))
    }

    pub(crate) fn list_clips(&self) -> Result<Vec<Clip>, String> {
        let mut stmt = self
            .conn
            .prepare(
                "SELECT id, kind, captured_at, data, blob_name, thumb_blob FROM clips \
                 WHERE removed_at IS NULL ORDER BY seq DESC",
            )
            .map_err(sql)?;
        let rows = stmt
            .query_map([], |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, i64>(2)?,
                    r.get::<_, Vec<u8>>(3)?,
                    r.get::<_, Option<String>>(4)?,
                    r.get::<_, Option<String>>(5)?,
                ))
            })
            .map_err(sql)?;
        let mut out = Vec::new();
        for row in rows {
            let (id, kind, captured_at, ct, blob, thumb) = row.map_err(sql)?;
            let d: ClipData = self.s.open_json(&clip_owner(&id), field::DATA, &ct)?;
            out.push(Clip {
                kind: if kind == "image" {
                    ClipKind::Image
                } else {
                    ClipKind::Text
                },
                id,
                label: d.label,
                value: d.value,
                is_url: d.is_url,
                source_app: d.source_app,
                mime: d.mime,
                captured_at,
                has_image: blob.is_some(),
                has_thumb: thumb.is_some(),
            });
        }
        Ok(out)
    }

    /// Insert a prepared clip at the head and trim; returns blobs to delete.
    fn push_clip(
        &self,
        c: &NewClip,
        limits: ClipLimits,
        bump_image_seq: bool,
    ) -> Result<Vec<String>, String> {
        let tx = self.conn.unchecked_transaction().map_err(sql)?;
        if bump_image_seq {
            let n: u64 = kv::get(&self.s, &tx, kv::IMAGE_SEQ)?;
            kv::put(&self.s, &tx, kv::IMAGE_SEQ, &(n + 1))?;
        }
        insert_clip(&self.s, &tx, c, next_seq(&tx)?)?;
        let mut gone = trim(&tx, limits)?;
        gone.extend(purge_removed(&tx, now_ms() - UNDO_WINDOW_MS)?);
        tx.commit().map_err(sql)?;
        Ok(gone)
    }

    /// Record a text copy. `None` when it repeats the newest clip (same text
    /// and source app) or exceeds the byte budget on its own.
    pub(crate) fn ingest_text(
        &self,
        value: &str,
        is_url: bool,
        source_app: Option<&str>,
        limits: ClipLimits,
    ) -> Result<Option<(String, Vec<String>)>, String> {
        if value.trim().is_empty() || value.len() as u64 > limits.max_bytes {
            return Ok(None);
        }
        let label = label_for_clip_value(value);
        if let Some(h) = self.head_clip()? {
            if h.kind == ClipKind::Text
                && h.data.source_app.as_deref().unwrap_or("") == source_app.unwrap_or("")
                && h.data.value.as_deref().unwrap_or("") == value
                && h.data.label == label
            {
                return Ok(None);
            }
        }
        let c = NewClip {
            id: uuid::Uuid::new_v4().to_string(),
            kind: ClipKind::Text,
            captured_at: now_ms(),
            bytes: value.len() as u64,
            data: ClipData {
                value: Some(value.to_string()),
                label,
                is_url,
                source_app: source_app.map(str::to_string),
                ..Default::default()
            },
            blob_name: None,
            thumb_blob: None,
        };
        let gone = self.push_clip(&c, limits, false)?;
        Ok(Some((c.id, gone)))
    }

    /// Record an image copy (PNG). Labelled "Pasted image N", N counting up
    /// across sessions. `None` for a repeat of the newest clip (same pixels
    /// and source app) or an image over the byte budget.
    pub(crate) fn ingest_image(
        &self,
        png: &[u8],
        source_app: Option<&str>,
        limits: ClipLimits,
    ) -> Result<Option<(String, Vec<String>)>, String> {
        if png.is_empty() {
            return Ok(None);
        }
        if let Some(h) = self.head_clip()? {
            let same_source =
                h.data.source_app.as_deref().unwrap_or("") == source_app.unwrap_or("");
            if h.kind == ClipKind::Image && same_source {
                if let Some(blob) = &h.blob_name {
                    let own = clip_owner(&h.id);
                    // Cheap size check first; only equal sizes are decrypted.
                    if h.bytes as usize >= png.len()
                        && self.s.read_blob(blob, &image_binding(&own)).ok().as_deref() == Some(png)
                    {
                        return Ok(None);
                    }
                }
            }
        }
        let thumb = png_thumbnail(png, THUMB_MAX);
        let total = png.len() as u64 + thumb.as_ref().map_or(0, |t| t.len() as u64);
        if total > limits.max_bytes {
            return Ok(None);
        }
        let id = uuid::Uuid::new_v4().to_string();
        let n: u64 = kv::get(&self.s, &self.conn, kv::IMAGE_SEQ)?;
        let (blob_name, thumb_blob, bytes) =
            write_clip_blobs(&self.s, &id, Some(png), thumb.as_deref())?;
        let c = NewClip {
            id,
            kind: ClipKind::Image,
            captured_at: now_ms(),
            bytes,
            data: ClipData {
                label: format!("Pasted image {}", n + 1),
                source_app: source_app.map(str::to_string),
                mime: Some("image/png".into()),
                thumb_mime: thumb.as_ref().map(|_| "image/png".into()),
                ..Default::default()
            },
            blob_name,
            thumb_blob,
        };
        match self.push_clip(&c, limits, true) {
            Ok(gone) => Ok(Some((c.id, gone))),
            Err(e) => {
                self.s
                    .delete_blobs(c.blob_name.iter().chain(c.thumb_blob.iter()));
                Err(e)
            }
        }
    }

    /// Mark clips removed (restorable for a while).
    pub(crate) fn remove_clips(&self, ids: &[String]) -> Result<Vec<String>, String> {
        let now = now_ms();
        let tx = self.conn.unchecked_transaction().map_err(sql)?;
        let mut removed = Vec::new();
        for id in ids {
            let n = tx
                .execute(
                    "UPDATE clips SET removed_at=?1 WHERE id=?2 AND removed_at IS NULL",
                    params![now, id],
                )
                .map_err(sql)?;
            if n > 0 {
                removed.push(id.clone());
            }
        }
        tx.commit().map_err(sql)?;
        Ok(removed)
    }

    /// Remove every clip captured at or after `since` (ms), or all of them.
    /// Returns the removed ids, for Undo.
    pub(crate) fn clear_clips(&self, since: Option<i64>) -> Result<Vec<String>, String> {
        let ids: Vec<String> = {
            let mut stmt = self
                .conn
                .prepare(
                    "SELECT id FROM clips WHERE removed_at IS NULL AND captured_at >= ?1 \
                     ORDER BY seq DESC",
                )
                .map_err(sql)?;
            let rows = stmt
                .query_map([since.unwrap_or(i64::MIN)], |r| r.get::<_, String>(0))
                .map_err(sql)?;
            rows.collect::<Result<_, _>>().map_err(sql)?
        };
        self.remove_clips(&ids)
    }

    /// Bring removed clips back (Undo); returns blobs the ring then trimmed.
    pub(crate) fn restore_clips(
        &self,
        ids: &[String],
        limits: ClipLimits,
    ) -> Result<Vec<String>, String> {
        let tx = self.conn.unchecked_transaction().map_err(sql)?;
        for id in ids {
            tx.execute("UPDATE clips SET removed_at=NULL WHERE id=?1", [id])
                .map_err(sql)?;
        }
        let gone = trim(&tx, limits)?;
        tx.commit().map_err(sql)?;
        Ok(gone)
    }

    /// A text clip's value.
    pub(crate) fn clip_text(&self, id: &str) -> Result<String, String> {
        let (kind, data, _, _) = self.clip_row(id)?;
        match (kind, data.value) {
            (ClipKind::Text, Some(v)) => Ok(v),
            _ => Err(format!("clip {id} is not text")),
        }
    }

    /// An image clip's `(mime, bytes)`.
    pub(crate) fn clip_image(&self, id: &str) -> Result<(String, Vec<u8>), String> {
        let (_, data, blob, _) = self.clip_row(id)?;
        let blob = blob.ok_or_else(|| format!("clip {id} has no image"))?;
        let own = clip_owner(id);
        let bytes = self.s.read_blob(&blob, &image_binding(&own))?;
        Ok((data.mime.unwrap_or_else(|| "image/png".into()), bytes))
    }

    /// An image clip's thumbnail `(mime, bytes)`.
    pub(crate) fn clip_thumb(&self, id: &str) -> Result<(String, Vec<u8>), String> {
        let (_, data, _, thumb) = self.clip_row(id)?;
        let thumb = thumb.ok_or_else(|| format!("clip {id} has no thumbnail"))?;
        let own = clip_owner(id);
        let bytes = self.s.read_blob(&thumb, &thumb_binding(&own))?;
        Ok((data.thumb_mime.unwrap_or_else(|| "image/png".into()), bytes))
    }

    /// A clip's label, value and mime (for staging it on the Shelf).
    pub(crate) fn clip_parts(
        &self,
        id: &str,
    ) -> Result<(ClipKind, ClipData, Option<String>), String> {
        let (kind, data, blob, _) = self.clip_row(id)?;
        Ok((kind, data, blob))
    }
}

/// What the clipboard poll remembers between calls. Never holds a value.
#[derive(Default)]
pub(crate) struct ClipWatch {
    /// The change number seen last; `None` until the first poll after start
    /// or re-enable, which only records it (what was already on the
    /// pasteboard is not history).
    last_seen: Option<ChangeCount>,
    /// Change numbers of Quickboard's own writes, newest last.
    self_writes: VecDeque<ChangeCount>,
}

const SELF_WRITES_KEPT: usize = 32;

impl Core {
    /// Whether Clipboard history is on (cheap; no decryption).
    pub fn clipboard_history_enabled(&self) -> bool {
        self.history_on.load(std::sync::atomic::Ordering::Relaxed)
    }

    fn watch(&self) -> std::sync::MutexGuard<'_, ClipWatch> {
        self.watch
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    /// The ring's bounds.
    pub fn clip_limits(&self) -> ClipLimits {
        *self
            .clip_limits
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    /// Change the ring's bounds (tests; a future setting). Trims at once.
    pub fn set_clip_limits(&self, limits: ClipLimits) -> Result<(), String> {
        *self
            .clip_limits
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner) = limits;
        let gone = {
            let store = self.store();
            let tx = store.conn.unchecked_transaction().map_err(sql)?;
            let gone = trim(&tx, limits)?;
            tx.commit().map_err(sql)?;
            store.s.delete_blobs(gone.iter());
            gone
        };
        if !gone.is_empty() {
            self.emit(Change::Clips);
        }
        Ok(())
    }

    /// One step of the clipboard watcher: look at the pasteboard and record a
    /// new copy. Returns the new clip's id.
    ///
    /// Skips: everything while history is off; whatever was on the pasteboard
    /// when watching (re)started; Quickboard's own writes (by change number);
    /// copies offering a concealed/transient type (password managers);
    /// repeats of the newest clip.
    pub fn poll_clipboard(
        &self,
        pb: &dyn Pasteboard,
        source_app: Option<&str>,
    ) -> Result<Option<String>, String> {
        let mut w = self.watch();
        if !self.clipboard_history_enabled() {
            w.last_seen = None;
            return Ok(None);
        }
        let cc = pb.change_count();
        if w.last_seen == Some(cc) {
            return Ok(None);
        }
        let first = w.last_seen.is_none();
        w.last_seen = Some(cc);
        if first {
            return Ok(None);
        }
        if let Some(i) = w.self_writes.iter().position(|&c| c == cc) {
            w.self_writes.remove(i);
            return Ok(None);
        }
        if pb
            .offered_types()
            .iter()
            .any(|t| crate::clipboard::is_concealed_type(t))
        {
            return Ok(None);
        }
        let limits = self.clip_limits();
        let source_app = source_app.map(str::trim).filter(|s| !s.is_empty());
        let res = match pb.read() {
            Some(Capture::Text(text)) => {
                if text.trim().is_empty() {
                    return Ok(None);
                }
                let is_url = crate::clipboard::is_url(text.trim());
                self.store()
                    .ingest_text(&text, is_url, source_app, limits)?
            }
            Some(Capture::ImagePng(png)) => self.store().ingest_image(&png, source_app, limits)?,
            None => None,
        };
        drop(w);
        match res {
            Some((id, gone)) => {
                self.store().s.delete_blobs(gone.iter());
                self.emit(Change::Clips);
                Ok(Some(id))
            }
            None => Ok(None),
        }
    }

    fn note_self_write(w: &mut ClipWatch, cc: ChangeCount) {
        w.self_writes.push_back(cc);
        while w.self_writes.len() > SELF_WRITES_KEPT {
            w.self_writes.pop_front();
        }
    }

    /// Put text on the pasteboard and remember the write, so history skips it.
    pub fn write_text_to_pasteboard(&self, pb: &dyn Pasteboard, text: &str) -> Result<(), String> {
        let mut w = self.watch();
        let cc = pb.write_text(text).map_err(|e| e.to_string())?;
        Self::note_self_write(&mut w, cc);
        Ok(())
    }

    /// Put an image on the pasteboard and remember the write.
    pub fn write_image_to_pasteboard(
        &self,
        pb: &dyn Pasteboard,
        bytes: &[u8],
    ) -> Result<(), String> {
        let mut w = self.watch();
        let cc = pb.write_image(bytes).map_err(|e| e.to_string())?;
        Self::note_self_write(&mut w, cc);
        Ok(())
    }

    pub fn list_clips(&self) -> Result<Vec<Clip>, String> {
        self.store().list_clips()
    }

    /// Remove clips (Undo with [`Core::restore_clips`]).
    pub fn remove_clips(&self, ids: &[String]) -> Result<(), String> {
        self.store().remove_clips(ids)?;
        self.emit(Change::Clips);
        Ok(())
    }

    /// Remove every clip captured at or after `since` (ms), or every clip.
    /// Returns the removed ids, for Undo.
    pub fn clear_clips(&self, since: Option<i64>) -> Result<Vec<String>, String> {
        let ids = self.store().clear_clips(since)?;
        self.emit(Change::Clips);
        Ok(ids)
    }

    pub fn restore_clips(&self, ids: &[String]) -> Result<(), String> {
        let limits = self.clip_limits();
        {
            let store = self.store();
            let gone = store.restore_clips(ids, limits)?;
            store.s.delete_blobs(gone.iter());
        }
        self.emit(Change::Clips);
        Ok(())
    }

    /// An image clip's `(mime, bytes)`, for display.
    pub fn clip_image(&self, id: &str) -> Result<(String, Vec<u8>), String> {
        self.store().clip_image(id)
    }

    /// An image clip's thumbnail `(mime, bytes)`.
    pub fn clip_thumbnail(&self, id: &str) -> Result<(String, Vec<u8>), String> {
        self.store().clip_thumb(id)
    }

    /// Put a clip back on the pasteboard (paste/copy), skipped by history.
    /// Returns its kind (the UI hides the Tray before an image paste).
    pub fn copy_clip(&self, id: &str, pb: &dyn Pasteboard) -> Result<ClipKind, String> {
        let (kind, _, _) = self.store().clip_parts(id)?;
        match kind {
            ClipKind::Text => {
                let v = zeroize::Zeroizing::new(self.store().clip_text(id)?);
                self.write_text_to_pasteboard(pb, &v)?;
            }
            ClipKind::Image => {
                let (_, bytes) = self.store().clip_image(id)?;
                self.write_image_to_pasteboard(pb, &bytes)?;
            }
        }
        Ok(kind)
    }

    /// Decrypt an image clip into the drag temp folder for drag-out. Release
    /// the file with [`Core::release_drag_files`] when the drag ends.
    pub fn clip_to_temp(&self, id: &str) -> Result<String, String> {
        let (_, data, _) = self.store().clip_parts(id)?;
        let (mime, bytes) = self.store().clip_image(id)?;
        let ext = crate::mime::ext_for_mime(&mime);
        let name = crate::staging::safe_file_name(&data.label, ext);
        self.write_drag_file(&name, &mut Cursor::new(bytes))
    }
}

#[cfg(test)]
mod tests {
    use super::label_for_clip_value;

    #[test]
    fn a_link_is_labelled_by_its_host_without_www() {
        assert_eq!(
            label_for_clip_value("https://www.example.com/some/path"),
            "example.com"
        );
        assert_eq!(
            label_for_clip_value("https://sub.example.com"),
            "sub.example.com"
        );
        assert_eq!(
            label_for_clip_value("HTTP://User@Example.COM:8080/x?y"),
            "example.com"
        );
    }

    #[test]
    fn text_is_labelled_by_its_first_non_empty_line_capped_at_60() {
        assert_eq!(
            label_for_clip_value("\n\n  hello world  \nsecond line"),
            "hello world"
        );
        assert_eq!(label_for_clip_value(&"x".repeat(100)).chars().count(), 60);
        assert_eq!(label_for_clip_value(&"é".repeat(70)).chars().count(), 60);
    }

    #[test]
    fn empty_text_is_copied_and_a_bare_www_host_is_not_a_link() {
        assert_eq!(label_for_clip_value(""), "Copied");
        assert_eq!(label_for_clip_value("   \n  "), "Copied");
        assert_eq!(label_for_clip_value("www.example.com"), "www.example.com");
    }
}

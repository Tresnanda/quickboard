//! The Tray's Shelf: staged entries and the user's lanes (format v3).
//!
//! An entry references a board Item, holds text, or holds a file (an
//! encrypted blob bound to `tray:<id>`). Its label, text, mime and filename
//! are one JSON ciphertext; lane names are ciphertexts too. Entries are
//! ordered by `position`. Removing marks `removed_at` so Undo can restore;
//! removed rows are purged later (see [`crate::clips::purge_removed`]).
//!
//! Committing entries to the board ([`Core::tray_commit`]) is one
//! transaction: the new Items, their content types and the removal of the
//! entries commit together or not at all.

use std::io::{Cursor, Read};

use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};

use crate::appearance::{self, AppearancePatch, OwnerKind};
use crate::crypto::{field, Binding};
use crate::events::Change;
use crate::failpoint;
use crate::fsutil::now_ms;
use crate::platform::{Authorizer, Pasteboard};
use crate::seal::{owner, Sealer};
use crate::store::{sql, Store};
use crate::Core;

pub(crate) const TABLE: &str = "tray";
pub(crate) const LANE_TABLE: &str = "lane";

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum EntryKind {
    /// A reference to a board Item.
    Item,
    Text,
    File,
}

impl EntryKind {
    fn as_str(self) -> &'static str {
        match self {
            EntryKind::Item => "item",
            EntryKind::Text => "text",
            EntryKind::File => "file",
        }
    }

    fn parse(s: &str) -> Self {
        match s {
            "item" => EntryKind::Item,
            "file" => EntryKind::File,
            _ => EntryKind::Text,
        }
    }
}

/// One Shelf entry as listed (no file bytes).
#[derive(Serialize, Clone, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct TrayEntry {
    pub id: String,
    pub kind: EntryKind,
    pub label: String,
    pub item_id: Option<String>,
    pub value: Option<String>,
    pub is_url: bool,
    pub mime: Option<String>,
    pub filename: Option<String>,
    pub size: Option<u64>,
    /// The lane's name; `None` is Unsorted.
    pub lane: Option<String>,
    /// A temporary, commit-only entry (dropped if the commit is cancelled).
    pub transient: bool,
}

/// The sealed payload of an entry.
#[derive(Serialize, Deserialize, Clone, Default)]
#[serde(rename_all = "camelCase")]
pub(crate) struct EntryData {
    #[serde(default)]
    pub label: String,
    #[serde(default)]
    pub value: Option<String>,
    #[serde(default)]
    pub is_url: bool,
    #[serde(default)]
    pub mime: Option<String>,
    #[serde(default)]
    pub filename: Option<String>,
}

/// A new entry; for files, the blob is already written.
pub(crate) struct NewEntry {
    pub id: String,
    pub kind: EntryKind,
    pub item_id: Option<String>,
    pub lane: Option<String>,
    pub transient: bool,
    pub data: EntryData,
    pub blob_name: Option<String>,
    pub size: Option<u64>,
}

/// One entry to commit: its new Item's title and content type.
#[derive(Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct CommitEntry {
    pub id: String,
    pub title: String,
    #[serde(default)]
    pub content_type: Option<String>,
}

pub(crate) fn entry_owner(id: &str) -> String {
    owner(TABLE, id)
}

pub(crate) fn file_binding(owner: &str) -> Binding<'_> {
    Binding::record(owner, field::BLOB)
}

/// Lanes in order: `(id, name)`.
pub(crate) fn lanes(s: &Sealer, conn: &Connection) -> Result<Vec<(String, String)>, String> {
    let mut stmt = conn
        .prepare("SELECT id, name FROM tray_lanes ORDER BY position, id")
        .map_err(sql)?;
    let rows = stmt
        .query_map([], |r| {
            Ok((r.get::<_, String>(0)?, r.get::<_, Vec<u8>>(1)?))
        })
        .map_err(sql)?;
    let mut out = Vec::new();
    for row in rows {
        let (id, ct) = row.map_err(sql)?;
        let name = s.open_str(&owner(LANE_TABLE, &id), field::NAME, &ct)?;
        out.push((id, name));
    }
    Ok(out)
}

/// The lane named `name`, created at the end if missing.
pub(crate) fn ensure_lane(s: &Sealer, conn: &Connection, name: &str) -> Result<String, String> {
    if let Some((id, _)) = lanes(s, conn)?.into_iter().find(|(_, n)| n == name) {
        return Ok(id);
    }
    let id = uuid::Uuid::new_v4().to_string();
    let pos: i64 = conn
        .query_row(
            "SELECT COALESCE(MAX(position), -1) + 1 FROM tray_lanes",
            [],
            |r| r.get(0),
        )
        .map_err(sql)?;
    let ct = s.seal_str(&owner(LANE_TABLE, &id), field::NAME, name)?;
    conn.execute(
        "INSERT INTO tray_lanes (id, name, position) VALUES (?1, ?2, ?3)",
        params![id, ct, pos],
    )
    .map_err(sql)?;
    Ok(id)
}

pub(crate) fn insert_entry(s: &Sealer, conn: &Connection, e: &NewEntry) -> Result<(), String> {
    let lane_id = match e.lane.as_deref().map(str::trim).filter(|l| !l.is_empty()) {
        Some(l) => Some(ensure_lane(s, conn, l)?),
        None => None,
    };
    let pos: i64 = conn
        .query_row(
            "SELECT COALESCE(MAX(position), -1) + 1 FROM tray_entries",
            [],
            |r| r.get(0),
        )
        .map_err(sql)?;
    let ct = s.seal_json(&entry_owner(&e.id), field::DATA, &e.data)?;
    conn.execute(
        "INSERT INTO tray_entries (id, kind, item_id, lane_id, position, transient, data, \
         blob_name, size, created_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
        params![
            e.id,
            e.kind.as_str(),
            e.item_id,
            lane_id,
            pos,
            e.transient as i64,
            ct,
            e.blob_name,
            e.size.map(|s| s as i64),
            now_ms()
        ],
    )
    .map_err(sql)?;
    Ok(())
}

struct Stored {
    kind: EntryKind,
    item_id: Option<String>,
    data: EntryData,
    blob_name: Option<String>,
}

impl Store {
    fn entry(&self, conn: &Connection, id: &str) -> Result<Stored, String> {
        // (kind, item_id, data, blob_name)
        type EntryRow = (String, Option<String>, Vec<u8>, Option<String>);
        let row: Option<EntryRow> = conn
            .query_row(
                "SELECT kind, item_id, data, blob_name FROM tray_entries \
                 WHERE id=?1 AND removed_at IS NULL",
                [id],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
            )
            .optional()
            .map_err(sql)?;
        let (kind, item_id, ct, blob_name) =
            row.ok_or_else(|| format!("tray entry {id} not found"))?;
        Ok(Stored {
            kind: EntryKind::parse(&kind),
            item_id,
            data: self.s.open_json(&entry_owner(id), field::DATA, &ct)?,
            blob_name,
        })
    }

    pub(crate) fn tray_list(&self) -> Result<Vec<TrayEntry>, String> {
        let lane_names: std::collections::HashMap<String, String> =
            lanes(&self.s, &self.conn)?.into_iter().collect();
        let mut stmt = self
            .conn
            .prepare(
                "SELECT id, kind, item_id, lane_id, transient, data, size FROM tray_entries \
                 WHERE removed_at IS NULL ORDER BY position, created_at",
            )
            .map_err(sql)?;
        let rows = stmt
            .query_map([], |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, Option<String>>(2)?,
                    r.get::<_, Option<String>>(3)?,
                    r.get::<_, i64>(4)?,
                    r.get::<_, Vec<u8>>(5)?,
                    r.get::<_, Option<i64>>(6)?,
                ))
            })
            .map_err(sql)?;
        let mut out = Vec::new();
        for row in rows {
            let (id, kind, item_id, lane_id, transient, ct, size) = row.map_err(sql)?;
            let d: EntryData = self.s.open_json(&entry_owner(&id), field::DATA, &ct)?;
            out.push(TrayEntry {
                kind: EntryKind::parse(&kind),
                label: d.label,
                item_id,
                value: d.value,
                is_url: d.is_url,
                mime: d.mime,
                filename: d.filename,
                size: size.map(|s| s.max(0) as u64),
                lane: lane_id.and_then(|l| lane_names.get(&l).cloned()),
                transient: transient != 0,
                id,
            });
        }
        Ok(out)
    }

    pub(crate) fn tray_lanes(&self) -> Result<Vec<String>, String> {
        Ok(lanes(&self.s, &self.conn)?
            .into_iter()
            .map(|(_, n)| n)
            .collect())
    }

    fn tray_insert(&self, e: &NewEntry) -> Result<(), String> {
        let tx = self.conn.unchecked_transaction().map_err(sql)?;
        insert_entry(&self.s, &tx, e)?;
        tx.commit().map_err(sql)
    }

    /// Stage a board Item; `None` when it is already on the Shelf.
    pub(crate) fn tray_add_item(
        &self,
        item_id: &str,
        label: &str,
    ) -> Result<Option<String>, String> {
        self.row(item_id)?;
        let dup: bool = self
            .conn
            .prepare("SELECT 1 FROM tray_entries WHERE item_id=?1 AND removed_at IS NULL")
            .and_then(|mut s| s.exists([item_id]))
            .map_err(sql)?;
        if dup {
            return Ok(None);
        }
        let e = NewEntry {
            id: uuid::Uuid::new_v4().to_string(),
            kind: EntryKind::Item,
            item_id: Some(item_id.to_string()),
            lane: None,
            transient: false,
            data: EntryData {
                label: label.to_string(),
                ..Default::default()
            },
            blob_name: None,
            size: None,
        };
        self.tray_insert(&e)?;
        Ok(Some(e.id))
    }

    pub(crate) fn tray_add_text(
        &self,
        label: &str,
        value: &str,
        is_url: bool,
        lane: Option<&str>,
        transient: bool,
    ) -> Result<String, String> {
        let e = NewEntry {
            id: uuid::Uuid::new_v4().to_string(),
            kind: EntryKind::Text,
            item_id: None,
            lane: lane.map(str::to_string),
            transient,
            data: EntryData {
                label: label.to_string(),
                value: Some(value.to_string()),
                is_url,
                ..Default::default()
            },
            blob_name: None,
            size: None,
        };
        self.tray_insert(&e)?;
        Ok(e.id)
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn tray_add_file(
        &self,
        label: &str,
        filename: &str,
        mime: Option<&str>,
        src: &mut dyn Read,
        lane: Option<&str>,
        transient: bool,
    ) -> Result<String, String> {
        let id = uuid::Uuid::new_v4().to_string();
        let own = entry_owner(&id);
        let (blob, size) = self.s.write_blob(&file_binding(&own), src)?;
        let e = NewEntry {
            id,
            kind: EntryKind::File,
            item_id: None,
            lane: lane.map(str::to_string),
            transient,
            data: EntryData {
                label: label.to_string(),
                mime: mime.map(str::to_string),
                filename: Some(filename.to_string()),
                ..Default::default()
            },
            blob_name: Some(blob.clone()),
            size: Some(size),
        };
        if let Err(err) = self.tray_insert(&e) {
            self.s.delete_blobs([&blob]);
            return Err(err);
        }
        Ok(e.id)
    }

    /// Stage a clip on the Shelf: text as a text entry, an image as a file
    /// entry (its bytes re-encrypted for the entry).
    pub(crate) fn tray_add_clip(
        &self,
        clip_id: &str,
        lane: Option<&str>,
        transient: bool,
    ) -> Result<String, String> {
        let (kind, data, blob) = self.clip_parts(clip_id)?;
        match kind {
            crate::clips::ClipKind::Text => self.tray_add_text(
                &data.label,
                data.value.as_deref().unwrap_or(""),
                data.is_url,
                lane,
                transient,
            ),
            crate::clips::ClipKind::Image => {
                let blob = blob.ok_or("Couldn't stage image — its data expired")?;
                let cown = crate::clips::clip_owner(clip_id);
                let mut r = self
                    .s
                    .open_blob(&blob, &crate::clips::image_binding(&cown))?;
                let mime = data.mime.clone().unwrap_or_else(|| "image/png".into());
                let filename =
                    crate::staging::safe_file_name(&data.label, crate::mime::ext_for_mime(&mime));
                self.tray_add_file(&data.label, &filename, Some(&mime), &mut r, lane, transient)
            }
        }
    }

    /// Mark entries removed (Undo with [`Store::tray_restore`]).
    pub(crate) fn tray_remove(&self, ids: &[String]) -> Result<(), String> {
        let now = now_ms();
        let tx = self.conn.unchecked_transaction().map_err(sql)?;
        for id in ids {
            tx.execute(
                "UPDATE tray_entries SET removed_at=?1 WHERE id=?2 AND removed_at IS NULL",
                params![now, id],
            )
            .map_err(sql)?;
        }
        tx.commit().map_err(sql)
    }

    /// Remove every entry and every lane. Returns the removed entry ids.
    pub(crate) fn tray_clear(&self) -> Result<Vec<String>, String> {
        let ids: Vec<String> = {
            let mut stmt = self
                .conn
                .prepare("SELECT id FROM tray_entries WHERE removed_at IS NULL")
                .map_err(sql)?;
            let rows = stmt.query_map([], |r| r.get::<_, String>(0)).map_err(sql)?;
            rows.collect::<Result<_, _>>().map_err(sql)?
        };
        let now = now_ms();
        let tx = self.conn.unchecked_transaction().map_err(sql)?;
        tx.execute(
            "UPDATE tray_entries SET removed_at=?1, lane_id=NULL WHERE removed_at IS NULL",
            [now],
        )
        .map_err(sql)?;
        tx.execute("UPDATE tray_entries SET lane_id=NULL", [])
            .map_err(sql)?;
        tx.execute("DELETE FROM tray_lanes", []).map_err(sql)?;
        tx.commit().map_err(sql)?;
        Ok(ids)
    }

    /// Undo: bring removed entries back. With `lanes`, the lane list becomes
    /// exactly that (in order) and each entry's lane is restored from
    /// `entry_lanes` (`(entry id, lane)` pairs).
    pub(crate) fn tray_restore(
        &self,
        ids: &[String],
        lanes_now: Option<&[String]>,
        entry_lanes: &[(String, Option<String>)],
    ) -> Result<(), String> {
        let tx = self.conn.unchecked_transaction().map_err(sql)?;
        for id in ids {
            tx.execute("UPDATE tray_entries SET removed_at=NULL WHERE id=?1", [id])
                .map_err(sql)?;
        }
        if let Some(names) = lanes_now {
            set_lanes(&self.s, &tx, names)?;
        }
        for (id, lane) in entry_lanes {
            move_entry(&self.s, &tx, id, lane.as_deref())?;
        }
        tx.commit().map_err(sql)
    }

    pub(crate) fn tray_move(&self, ids: &[String], lane: Option<&str>) -> Result<(), String> {
        let tx = self.conn.unchecked_transaction().map_err(sql)?;
        for id in ids {
            move_entry(&self.s, &tx, id, lane)?;
        }
        tx.commit().map_err(sql)
    }

    pub(crate) fn tray_add_lane(&self, name: &str) -> Result<(), String> {
        let name = name.trim();
        if name.is_empty() {
            return Ok(());
        }
        let tx = self.conn.unchecked_transaction().map_err(sql)?;
        ensure_lane(&self.s, &tx, name)?;
        tx.commit().map_err(sql)
    }

    /// Rename a lane; onto an existing name, the two merge.
    pub(crate) fn tray_rename_lane(&self, old: &str, new: &str) -> Result<(), String> {
        let new = new.trim();
        if new.is_empty() || new == old {
            return Ok(());
        }
        let tx = self.conn.unchecked_transaction().map_err(sql)?;
        let all = lanes(&self.s, &tx)?;
        let Some((old_id, _)) = all.iter().find(|(_, n)| n == old) else {
            return Err(format!("lane “{old}” not found"));
        };
        match all.iter().find(|(_, n)| n == new) {
            Some((target, _)) => {
                tx.execute(
                    "UPDATE tray_entries SET lane_id=?1 WHERE lane_id=?2",
                    params![target, old_id],
                )
                .map_err(sql)?;
                tx.execute("DELETE FROM tray_lanes WHERE id=?1", [old_id])
                    .map_err(sql)?;
            }
            None => {
                let ct = self
                    .s
                    .seal_str(&owner(LANE_TABLE, old_id), field::NAME, new)?;
                tx.execute(
                    "UPDATE tray_lanes SET name=?1 WHERE id=?2",
                    params![ct, old_id],
                )
                .map_err(sql)?;
            }
        }
        tx.commit().map_err(sql)
    }

    /// Delete a lane; its entries fall back to Unsorted, never deleted.
    pub(crate) fn tray_remove_lane(&self, name: &str) -> Result<(), String> {
        let tx = self.conn.unchecked_transaction().map_err(sql)?;
        if let Some((id, _)) = lanes(&self.s, &tx)?.into_iter().find(|(_, n)| n == name) {
            tx.execute(
                "UPDATE tray_entries SET lane_id=NULL WHERE lane_id=?1",
                [&id],
            )
            .map_err(sql)?;
            tx.execute("DELETE FROM tray_lanes WHERE id=?1", [&id])
                .map_err(sql)?;
        }
        tx.commit().map_err(sql)
    }

    /// Hard-delete transient entries (a cancelled commit); returns blobs.
    pub(crate) fn tray_discard(&self, ids: &[String]) -> Result<Vec<String>, String> {
        let tx = self.conn.unchecked_transaction().map_err(sql)?;
        let mut gone = Vec::new();
        for id in ids {
            let blob: Option<Option<String>> = tx
                .query_row(
                    "SELECT blob_name FROM tray_entries WHERE id=?1 AND transient=1",
                    [id],
                    |r| r.get(0),
                )
                .optional()
                .map_err(sql)?;
            if let Some(b) = blob {
                gone.extend(b);
                tx.execute("DELETE FROM tray_entries WHERE id=?1", [id])
                    .map_err(sql)?;
            }
        }
        tx.commit().map_err(sql)?;
        Ok(gone)
    }

    /// A text entry's value, or a staged Item's (gate first, see Core).
    pub(crate) fn tray_entry(
        &self,
        id: &str,
    ) -> Result<(EntryKind, Option<String>, EntryData), String> {
        let st = self.entry(&self.conn, id)?;
        Ok((st.kind, st.item_id, st.data))
    }

    /// A file entry's `(filename, mime, reader)`.
    pub(crate) fn tray_open_file(
        &self,
        id: &str,
    ) -> Result<(String, Option<String>, crate::BlobReader), String> {
        let st = self.entry(&self.conn, id)?;
        let blob = st
            .blob_name
            .ok_or_else(|| format!("tray entry {id} has no file"))?;
        let own = entry_owner(id);
        let r = self.s.open_blob(&blob, &file_binding(&own))?;
        Ok((
            st.data.filename.unwrap_or_else(|| st.data.label.clone()),
            st.data.mime,
            r,
        ))
    }

    /// Commit Shelf entries to the board as one transaction. File bytes are
    /// re-encrypted for the new Items first; if anything fails, those blobs
    /// are deleted and nothing else changed. Returns `(item ids, blobs to
    /// delete after commit)`.
    pub(crate) fn tray_commit(
        &self,
        entries: &[CommitEntry],
        environment: &str,
        category: &str,
    ) -> Result<(Vec<String>, Vec<String>), String> {
        // Load every entry and prepare file Items before the transaction.
        let mut written: Vec<String> = Vec::new();
        let mut plan = Vec::new();
        let prep = (|| {
            for c in entries {
                let st = self.entry(&self.conn, &c.id)?;
                let title = c.title.trim();
                if title.is_empty() {
                    return Err("every entry needs a title".to_string());
                }
                match st.kind {
                    EntryKind::Text => plan.push((c, st, None)),
                    EntryKind::File => {
                        let blob = st
                            .blob_name
                            .clone()
                            .ok_or_else(|| format!("tray entry {} has no file", c.id))?;
                        let own = entry_owner(&c.id);
                        let mut r = self.s.open_blob(&blob, &file_binding(&own))?;
                        let filename = st
                            .data
                            .filename
                            .clone()
                            .unwrap_or_else(|| st.data.label.clone());
                        let mime = st
                            .data
                            .mime
                            .clone()
                            .unwrap_or_else(|| crate::mime::mime_guess_from_name(&filename));
                        let f = self.prepare_file(title, false, &filename, &mime, &mut r)?;
                        written.push(f.blob_name.clone());
                        plan.push((c, st, Some(f)));
                    }
                    EntryKind::Item => {
                        return Err("a staged board Item is already on the board".to_string())
                    }
                }
            }
            Ok(())
        })();
        if let Err(e) = prep {
            self.s.delete_blobs(written.iter());
            return Err(e);
        }

        let res = (|| {
            let tx = self.conn.unchecked_transaction().map_err(sql)?;
            let mut ids = Vec::new();
            let mut gone = Vec::new();
            for (i, (c, st, f)) in plan.iter().enumerate() {
                let title = c.title.trim();
                let id = match f {
                    None => self.insert_text(
                        &tx,
                        title,
                        category,
                        environment,
                        false,
                        st.data.value.as_deref().unwrap_or(""),
                    )?,
                    Some(f) => {
                        self.insert_file(&tx, f, category, environment, false)?;
                        f.id.clone()
                    }
                };
                if let Some(t) = c.content_type.as_deref().filter(|t| !t.is_empty()) {
                    appearance::patch(
                        &self.s,
                        &tx,
                        OwnerKind::Item,
                        &id,
                        &AppearancePatch {
                            content_type: Some(Some(t.to_string())),
                            ..Default::default()
                        },
                    )?;
                }
                tx.execute("DELETE FROM tray_entries WHERE id=?1", [&c.id])
                    .map_err(sql)?;
                gone.extend(st.blob_name.clone());
                ids.push(id);
                if i == 0 {
                    failpoint::hit(failpoint::TRAY_COMMIT_MID).map_err(|e| e.to_string())?;
                }
            }
            tx.commit().map_err(sql)?;
            Ok((ids, gone))
        })();
        if res.is_err() {
            self.s.delete_blobs(written.iter());
        }
        res
    }
}

fn set_lanes(s: &Sealer, conn: &Connection, names: &[String]) -> Result<(), String> {
    let existing = lanes(s, conn)?;
    for (id, n) in &existing {
        if !names.contains(n) {
            conn.execute(
                "UPDATE tray_entries SET lane_id=NULL WHERE lane_id=?1",
                [id],
            )
            .map_err(sql)?;
            conn.execute("DELETE FROM tray_lanes WHERE id=?1", [id])
                .map_err(sql)?;
        }
    }
    for (pos, n) in names.iter().enumerate() {
        let id = ensure_lane(s, conn, n)?;
        conn.execute(
            "UPDATE tray_lanes SET position=?1 WHERE id=?2",
            params![pos as i64, id],
        )
        .map_err(sql)?;
    }
    Ok(())
}

fn move_entry(s: &Sealer, conn: &Connection, id: &str, lane: Option<&str>) -> Result<(), String> {
    let lane_id = match lane.map(str::trim).filter(|l| !l.is_empty()) {
        Some(l) => Some(ensure_lane(s, conn, l)?),
        None => None,
    };
    conn.execute(
        "UPDATE tray_entries SET lane_id=?1 WHERE id=?2",
        params![lane_id, id],
    )
    .map_err(sql)?;
    Ok(())
}

impl Core {
    pub fn tray_entries(&self) -> Result<Vec<TrayEntry>, String> {
        self.store().tray_list()
    }

    pub fn tray_lanes(&self) -> Result<Vec<String>, String> {
        self.store().tray_lanes()
    }

    fn tray_changed<T>(&self, r: Result<T, String>) -> Result<T, String> {
        if r.is_ok() {
            self.emit(Change::Tray);
        }
        r
    }

    /// Stage a board Item; `None` when it is already staged.
    pub fn tray_add_item(&self, item_id: &str, label: &str) -> Result<Option<String>, String> {
        let r = self.store().tray_add_item(item_id, label);
        self.tray_changed(r)
    }

    pub fn tray_add_text(
        &self,
        label: &str,
        value: &str,
        is_url: bool,
        lane: Option<&str>,
        transient: bool,
    ) -> Result<String, String> {
        let r = self
            .store()
            .tray_add_text(label, value, is_url, lane, transient);
        self.tray_changed(r)
    }

    /// Stage dropped bytes (a `data:` URL) as an encrypted file entry.
    pub fn tray_add_data_url(
        &self,
        data_url: &str,
        name: &str,
        label: &str,
        lane: Option<&str>,
    ) -> Result<String, String> {
        let (mime, bytes) = crate::files::parse_data_url(data_url)?;
        let mime = Some(mime).filter(|m| !m.is_empty());
        let filename =
            crate::staging::safe_file_name(name, crate::mime::ext_for_mime(mime.unwrap_or("")));
        let r = self.store().tray_add_file(
            label,
            &filename,
            mime,
            &mut Cursor::new(bytes),
            lane,
            false,
        );
        self.tray_changed(r)
    }

    /// Stage a file from disk (a drop from Finder) as an encrypted file entry,
    /// streamed: its bytes are never held whole. The mime is guessed from the
    /// name; an unknown one is stored as none.
    pub fn tray_add_path(
        &self,
        path: &std::path::Path,
        label: &str,
        lane: Option<&str>,
    ) -> Result<String, String> {
        let name = path
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_default();
        let mime = crate::mime::mime_guess_from_name(&name);
        let mime = Some(mime.as_str()).filter(|m| *m != "application/octet-stream");
        let mut file = std::fs::File::open(path).map_err(|e| format!("{}: {e}", path.display()))?;
        if file.metadata().map(|m| m.is_dir()).unwrap_or(false) {
            return Err(format!("{} is a folder", path.display()));
        }
        let filename = crate::staging::safe_file_name(&name, "");
        let r = self
            .store()
            .tray_add_file(label, &filename, mime, &mut file, lane, false);
        self.tray_changed(r)
    }

    /// Stage a clip on the Shelf (an image's bytes are copied, encrypted).
    pub fn tray_add_clip(
        &self,
        clip_id: &str,
        lane: Option<&str>,
        transient: bool,
    ) -> Result<String, String> {
        let r = self.store().tray_add_clip(clip_id, lane, transient);
        self.tray_changed(r)
    }

    pub fn tray_remove(&self, ids: &[String]) -> Result<(), String> {
        let r = self.store().tray_remove(ids);
        self.tray_changed(r)
    }

    /// Remove every entry and lane; returns the removed ids (for Undo).
    pub fn tray_clear(&self) -> Result<Vec<String>, String> {
        let r = self.store().tray_clear();
        self.tray_changed(r)
    }

    /// Undo a remove or clear. See [`Store::tray_restore`].
    pub fn tray_restore(
        &self,
        ids: &[String],
        lanes: Option<&[String]>,
        entry_lanes: &[(String, Option<String>)],
    ) -> Result<(), String> {
        let r = self.store().tray_restore(ids, lanes, entry_lanes);
        self.tray_changed(r)
    }

    /// Move entries to a lane (`None`: Unsorted); a new name creates the lane.
    pub fn tray_move(&self, ids: &[String], lane: Option<&str>) -> Result<(), String> {
        let r = self.store().tray_move(ids, lane);
        self.tray_changed(r)
    }

    pub fn tray_add_lane(&self, name: &str) -> Result<(), String> {
        let r = self.store().tray_add_lane(name);
        self.tray_changed(r)
    }

    pub fn tray_rename_lane(&self, old: &str, new: &str) -> Result<(), String> {
        let r = self.store().tray_rename_lane(old, new);
        self.tray_changed(r)
    }

    pub fn tray_remove_lane(&self, name: &str) -> Result<(), String> {
        let r = self.store().tray_remove_lane(name);
        self.tray_changed(r)
    }

    /// Drop transient entries (a cancelled "Save to board").
    pub fn tray_discard(&self, ids: &[String]) -> Result<(), String> {
        let r = {
            let store = self.store();
            store
                .tray_discard(ids)
                .map(|gone| store.s.delete_blobs(gone.iter()))
        };
        self.tray_changed(r)
    }

    /// Commit entries to the board in one transaction (all or nothing).
    /// Returns the new Item ids.
    pub fn tray_commit(
        &self,
        entries: &[CommitEntry],
        environment: &str,
        category: &str,
    ) -> Result<Vec<String>, String> {
        let ids = {
            let store = self.store();
            let (ids, gone) = store.tray_commit(entries, environment, category)?;
            store.s.delete_blobs(gone.iter());
            ids
        };
        self.emit(Change::Items { ids: ids.clone() });
        self.emit(Change::Taxonomy);
        self.emit(Change::Appearance);
        self.emit(Change::Tray);
        Ok(ids)
    }

    /// A file entry's image bytes `(mime, bytes)`, for previews.
    pub fn tray_image(&self, id: &str) -> Result<(String, Vec<u8>), String> {
        let (filename, mime, mut r) = self.store().tray_open_file(id)?;
        let mut bytes = Vec::new();
        r.read_to_end(&mut bytes)
            .map_err(|e| format!("tray entry {id}: {e}"))?;
        Ok((
            mime.unwrap_or_else(|| crate::mime::mime_guess_from_name(&filename)),
            bytes,
        ))
    }

    /// Decrypt a file entry into the drag temp folder for drag-out. Release it
    /// with [`Core::release_drag_files`] when the drag ends.
    pub fn tray_file_to_temp(&self, id: &str) -> Result<String, String> {
        let (filename, _, mut r) = self.store().tray_open_file(id)?;
        self.write_drag_file(&filename, &mut r)
    }

    /// The text a Shelf entry pastes: its own text, or (gated) its Item's.
    pub fn tray_entry_text(&self, id: &str, auth: &dyn Authorizer) -> Result<String, String> {
        let (kind, item_id, data) = self.store().tray_entry(id)?;
        match kind {
            EntryKind::Text => Ok(data.value.unwrap_or_default()),
            EntryKind::Item => self.get_text_value(item_id.as_deref().unwrap_or(""), auth),
            EntryKind::File => Err("a file can't be pasted as text".into()),
        }
    }

    /// Put a Shelf entry's text (or its Item's, gated) on the pasteboard,
    /// skipped by history. An Item entry records a use of its Item.
    pub fn copy_tray_entry(
        &self,
        id: &str,
        auth: &dyn Authorizer,
        pb: &dyn Pasteboard,
    ) -> Result<(), String> {
        let v = zeroize::Zeroizing::new(self.tray_entry_text(id, auth)?);
        self.write_text_to_pasteboard(pb, &v)?;
        if let (EntryKind::Item, Some(item)) = {
            let (kind, item_id, _) = self.store().tray_entry(id)?;
            (kind, item_id)
        } {
            self.record_use(&item);
        }
        Ok(())
    }
}

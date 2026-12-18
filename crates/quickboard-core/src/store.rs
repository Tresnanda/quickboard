//! The Item store over the schema in [`crate::migrate`].
//!
//! Plaintext columns are ids, timestamps (milliseconds), flags, sizes and
//! kinds; the label, the text body and the file metadata are v2 ciphertexts
//! bound to their row. Items reference their Environment and Category by id
//! (see [`crate::taxonomy`]); callers place Items by name and the store
//! resolves (or creates) the rows in the same transaction.
//!
//! A deleted Item is a tombstone: `deleted_at` is set and every ciphertext and
//! reference is cleared. Its blob is removed by the caller after the commit.

use std::collections::{HashMap, HashSet};
use std::io::Read;
use std::path::Path;

use rusqlite::{params, Connection, OptionalExtension};

use crate::blobs::{self, BlobReader};
use crate::crypto::{field, AadKind, Binding};
use crate::fsutil::now_ms;
use crate::model::{FileInfo, Item, Kind};
use crate::seal::Sealer;

pub(crate) struct Store {
    pub(crate) conn: Connection,
    pub(crate) s: Sealer,
}

pub(crate) fn sql(e: rusqlite::Error) -> String {
    e.to_string()
}

pub(crate) fn kind_of(s: &str) -> Kind {
    if s == "File" {
        Kind::File
    } else {
        Kind::Text
    }
}

pub(crate) fn aad_kind(kind: &Kind) -> AadKind {
    match kind {
        Kind::Text => AadKind::Text,
        Kind::File => AadKind::File,
    }
}

/// The content-type hint stored for a non-confidential file.
pub(crate) fn file_content_type(mime: &str) -> &'static str {
    if mime.starts_with("image/") {
        "image"
    } else {
        "file"
    }
}

/// The encrypted `file_meta` field: what the plaintext columns may not hold.
#[derive(serde::Serialize, serde::Deserialize)]
pub(crate) struct FileMeta {
    pub filename: String,
    pub mime: String,
}

/// One row as needed to re-encrypt it.
pub(crate) struct Row {
    pub kind: Kind,
    pub confidential: bool,
    pub body: Option<Vec<u8>>,
    pub file_meta: Option<Vec<u8>>,
    pub blob_name: Option<String>,
    pub category_id: Option<String>,
}

/// A new file Item's encrypted columns, prepared before its transaction.
pub(crate) struct NewFile {
    pub id: String,
    pub label: Vec<u8>,
    pub file_meta: Vec<u8>,
    pub blob_name: String,
    pub mime: String,
    pub size: u64,
}

impl Store {
    pub(crate) fn new(conn: Connection, s: Sealer) -> Self {
        Store { conn, s }
    }

    pub(crate) fn blob_dir(&self) -> &Path {
        self.s.blob_dir()
    }

    fn open_item(&self, b: &Binding, ct: &[u8]) -> Result<Vec<u8>, String> {
        self.s.open(b, ct).map_err(|e| format!("item {e}"))
    }

    pub(crate) fn row(&self, id: &str) -> Result<Row, String> {
        self.conn
            .query_row(
                "SELECT kind, confidential, body, file_meta, blob_name, category_id FROM items \
                 WHERE id=?1 AND deleted_at IS NULL",
                [id],
                |r| {
                    Ok(Row {
                        kind: kind_of(&r.get::<_, String>(0)?),
                        confidential: r.get::<_, i64>(1)? != 0,
                        body: r.get(2)?,
                        file_meta: r.get(3)?,
                        blob_name: r.get(4)?,
                        category_id: r.get(5)?,
                    })
                },
            )
            .optional()
            .map_err(sql)?
            .ok_or_else(|| format!("item {id} not found"))
    }

    pub(crate) fn decrypt_field(
        &self,
        id: &str,
        row: &Row,
        name: &str,
        ct: &Option<Vec<u8>>,
    ) -> Result<Vec<u8>, String> {
        let ct = ct
            .as_deref()
            .ok_or_else(|| format!("item {id}: no {name}"))?;
        self.open_item(
            &Binding::item(id, name, row.confidential, aad_kind(&row.kind)),
            ct,
        )
    }

    pub(crate) fn add_text(
        &self,
        label: &str,
        category: &str,
        environment: &str,
        confidential: bool,
        value: &str,
    ) -> Result<String, String> {
        let tx = self.conn.unchecked_transaction().map_err(sql)?;
        let id = self.insert_text(&tx, label, category, environment, confidential, value)?;
        tx.commit().map_err(sql)?;
        Ok(id)
    }

    /// Insert a text Item inside the caller's transaction.
    pub(crate) fn insert_text(
        &self,
        conn: &Connection,
        label: &str,
        category: &str,
        environment: &str,
        confidential: bool,
        value: &str,
    ) -> Result<String, String> {
        let id = uuid::Uuid::new_v4().to_string();
        let b = |f| Binding::item(&id, f, confidential, AadKind::Text);
        let label_ct = self.s.seal(&b(field::LABEL), label.as_bytes())?;
        let body_ct = self.s.seal(&b(field::BODY), value.as_bytes())?;
        let (env_id, cat_id) = self.place(conn, environment, category)?;
        let now = now_ms();
        conn.execute(
            "INSERT INTO items (id, kind, confidential, pinned, label, category_id, environment_id, \
             body, size, created_at, updated_at, last_used_at, use_count) \
             VALUES (?1, 'Text', ?2, 0, ?3, ?4, ?5, ?6, ?7, ?8, ?8, ?8, 0)",
            params![
                id,
                confidential as i64,
                label_ct,
                cat_id,
                env_id,
                body_ct,
                value.len() as i64,
                now
            ],
        )
        .map_err(sql)?;
        Ok(id)
    }

    /// Write a file Item's blob and seal its columns, before any transaction.
    /// The caller inserts it with [`Store::insert_file`] or deletes the blob.
    pub(crate) fn prepare_file(
        &self,
        label: &str,
        confidential: bool,
        filename: &str,
        mime: &str,
        src: &mut dyn Read,
    ) -> Result<NewFile, String> {
        let id = uuid::Uuid::new_v4().to_string();
        let b = |f| Binding::item(&id, f, confidential, AadKind::File);
        let (blob_name, size) = self.s.write_blob(&b(field::FILE), src)?;
        let sealed = (|| {
            let meta = serde_json::to_vec(&FileMeta {
                filename: filename.to_string(),
                mime: mime.to_string(),
            })
            .map_err(|e| e.to_string())?;
            Ok::<_, String>((
                self.s.seal(&b(field::LABEL), label.as_bytes())?,
                self.s.seal(&b(field::FILE_META), &meta)?,
            ))
        })();
        match sealed {
            Ok((label, file_meta)) => Ok(NewFile {
                id,
                label,
                file_meta,
                blob_name,
                mime: mime.to_string(),
                size,
            }),
            Err(e) => {
                let _ = blobs::delete(self.blob_dir(), &blob_name);
                Err(e)
            }
        }
    }

    pub(crate) fn insert_file(
        &self,
        conn: &Connection,
        f: &NewFile,
        category: &str,
        environment: &str,
        confidential: bool,
    ) -> Result<(), String> {
        let (env_id, cat_id) = self.place(conn, environment, category)?;
        let (mime_col, ct_col) = if confidential {
            (None, None)
        } else {
            (Some(f.mime.as_str()), Some(file_content_type(&f.mime)))
        };
        let now = now_ms();
        conn.execute(
            "INSERT INTO items (id, kind, confidential, pinned, label, category_id, environment_id, \
             file_meta, blob_name, content_type, mime, size, created_at, updated_at, \
             last_used_at, use_count) \
             VALUES (?1, 'File', ?2, 0, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?11, ?11, 0)",
            params![
                f.id,
                confidential as i64,
                f.label,
                cat_id,
                env_id,
                f.file_meta,
                f.blob_name,
                ct_col,
                mime_col,
                f.size as i64,
                now
            ],
        )
        .map_err(sql)?;
        Ok(())
    }

    /// Store `src` as a file Item. The blob is written first under a fresh
    /// name; if the row can't be inserted it is removed again (and a crash in
    /// between leaves an orphan the startup sweep reclaims).
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn add_file(
        &self,
        label: &str,
        category: &str,
        environment: &str,
        confidential: bool,
        filename: &str,
        mime: &str,
        src: &mut dyn Read,
    ) -> Result<String, String> {
        let f = self.prepare_file(label, confidential, filename, mime, src)?;
        let res = (|| {
            let tx = self.conn.unchecked_transaction().map_err(sql)?;
            self.insert_file(&tx, &f, category, environment, confidential)?;
            tx.commit().map_err(sql)
        })();
        if let Err(e) = res {
            let _ = blobs::delete(self.blob_dir(), &f.blob_name);
            return Err(e);
        }
        Ok(f.id)
    }

    /// A file Item's metadata.
    pub(crate) fn file_info(&self, id: &str) -> Result<FileInfo, String> {
        let row = self.row(id)?;
        if row.kind != Kind::File {
            return Err(format!("item {id} is not a file"));
        }
        let meta: FileMeta = serde_json::from_slice(&self.decrypt_field(
            id,
            &row,
            field::FILE_META,
            &row.file_meta,
        )?)
        .map_err(|e| format!("item {id}: bad file metadata: {e}"))?;
        let size: i64 = self
            .conn
            .query_row("SELECT size FROM items WHERE id=?1", [id], |r| {
                r.get::<_, Option<i64>>(0)
            })
            .map_err(sql)?
            .unwrap_or(0);
        Ok(FileInfo {
            filename: meta.filename,
            mime: meta.mime,
            size: size as u64,
        })
    }

    /// Open a file Item's bytes as a decrypting stream.
    pub(crate) fn open_file(&self, id: &str) -> Result<(FileInfo, BlobReader), String> {
        let info = self.file_info(id)?;
        let row = self.row(id)?;
        let name = row
            .blob_name
            .as_deref()
            .ok_or_else(|| format!("item {id} has no file"))?;
        let reader = self.s.open_blob(
            name,
            &Binding::item(id, field::FILE, row.confidential, AadKind::File),
        )?;
        Ok((info, reader))
    }

    /// A file Item's metadata and whole decrypted bytes.
    pub(crate) fn read_file(&self, id: &str) -> Result<(FileInfo, Vec<u8>), String> {
        let (info, mut reader) = self.open_file(id)?;
        let mut bytes = Vec::with_capacity(info.size as usize);
        reader
            .read_to_end(&mut bytes)
            .map_err(|e| format!("item {id}: {e}"))?;
        Ok((info, bytes))
    }

    pub(crate) fn get_text(&self, id: &str) -> Result<String, String> {
        let row = self.row(id)?;
        if row.kind != Kind::Text {
            return Err(format!("item {id} is not text"));
        }
        let pt = self.decrypt_field(id, &row, field::BODY, &row.body)?;
        String::from_utf8(pt).map_err(|e| e.to_string())
    }

    /// Whether a live Item is Confidential: the cheap lookup that decides if
    /// the gate must run before its body is read.
    pub(crate) fn is_confidential(&self, id: &str) -> Result<bool, String> {
        Ok(self.row(id)?.confidential)
    }

    pub(crate) fn list(&self) -> Result<Vec<Item>, String> {
        let envs: HashMap<String, String> = self
            .environments(&self.conn)?
            .into_iter()
            .map(|e| (e.id, e.name))
            .collect();
        let cats: HashMap<String, String> = self
            .categories(&self.conn)?
            .into_iter()
            .map(|c| (c.id, c.name))
            .collect();
        let mut stmt = self
            .conn
            .prepare(
                "SELECT id, kind, confidential, pinned, label, category_id, environment_id, mime, \
                 created_at, updated_at, last_used_at, use_count \
                 FROM items WHERE deleted_at IS NULL ORDER BY rowid",
            )
            .map_err(sql)?;
        let rows = stmt
            .query_map([], |r| {
                Ok((
                    r.get::<_, Option<Vec<u8>>>(4)?,
                    Item {
                        id: r.get(0)?,
                        kind: kind_of(&r.get::<_, String>(1)?),
                        confidential: r.get::<_, i64>(2)? != 0,
                        pinned: r.get::<_, i64>(3)? != 0,
                        label: String::new(),
                        category: String::new(),
                        category_id: r.get::<_, Option<String>>(5)?.unwrap_or_default(),
                        environment: String::new(),
                        environment_id: r.get::<_, Option<String>>(6)?.unwrap_or_default(),
                        mime: r.get(7)?,
                        created_at: r.get(8)?,
                        updated_at: r.get(9)?,
                        last_used_at: r.get(10)?,
                        use_count: r.get(11)?,
                    },
                ))
            })
            .map_err(sql)?;
        let mut items = Vec::new();
        for row in rows {
            let (label_ct, mut item) = row.map_err(sql)?;
            let ct = label_ct.ok_or_else(|| format!("item {}: no label", item.id))?;
            let b = Binding::item(
                &item.id,
                field::LABEL,
                item.confidential,
                aad_kind(&item.kind),
            );
            item.label = String::from_utf8(self.open_item(&b, &ct)?).map_err(|e| e.to_string())?;
            item.category = cats.get(&item.category_id).cloned().unwrap_or_default();
            item.environment = envs.get(&item.environment_id).cloned().unwrap_or_default();
            items.push(item);
        }
        Ok(items)
    }

    pub(crate) fn set_pinned(&self, id: &str, pinned: bool) -> Result<(), String> {
        self.row(id)?;
        self.conn
            .execute(
                "UPDATE items SET pinned=?1, updated_at=?2 WHERE id=?3 AND deleted_at IS NULL",
                params![pinned as i64, now_ms(), id],
            )
            .map_err(sql)?;
        Ok(())
    }

    /// Tombstone `id`, drop its appearance and Tray references, and return the
    /// blob names the caller deletes after this commit.
    pub(crate) fn delete(&self, id: &str) -> Result<Vec<String>, String> {
        let row = self.row(id)?;
        let now = now_ms();
        let tx = self.conn.unchecked_transaction().map_err(sql)?;
        tx.execute(
            "UPDATE items SET deleted_at=?1, updated_at=?1, label=NULL, body=NULL, file_meta=NULL, \
             blob_name=NULL, content_type=NULL, mime=NULL, size=NULL, category_id=NULL, \
             environment_id=NULL WHERE id=?2",
            params![now, id],
        )
        .map_err(sql)?;
        let mut gone: Vec<String> = row.blob_name.into_iter().collect();
        gone.extend(crate::appearance::drop_appearance(
            &tx,
            crate::appearance::OwnerKind::Item,
            id,
        )?);
        tx.execute("DELETE FROM tray_entries WHERE item_id=?1", [id])
            .map_err(sql)?;
        tx.commit().map_err(sql)?;
        Ok(gone)
    }

    /// Names of every blob a live record references (Items, covers, clips,
    /// Tray files, legacy files awaiting import, cached generated covers).
    pub(crate) fn live_blob_names(&self) -> Result<HashSet<String>, String> {
        let mut names = HashSet::new();
        for q in [
            "SELECT blob_name FROM items WHERE deleted_at IS NULL AND blob_name IS NOT NULL",
            "SELECT cover_blob FROM appearance WHERE cover_blob IS NOT NULL",
            "SELECT blob_name FROM clips WHERE blob_name IS NOT NULL",
            "SELECT thumb_blob FROM clips WHERE thumb_blob IS NOT NULL",
            "SELECT blob_name FROM tray_entries WHERE blob_name IS NOT NULL",
            "SELECT blob_name FROM legacy_files",
            "SELECT blob_name FROM cover_cache",
        ] {
            let mut stmt = self.conn.prepare(q).map_err(sql)?;
            let rows = stmt.query_map([], |r| r.get::<_, String>(0)).map_err(sql)?;
            for n in rows {
                names.insert(n.map_err(sql)?);
            }
        }
        Ok(names)
    }

    /// Move an Item to another Environment, into the Category of the same
    /// name there (created if missing).
    pub(crate) fn set_environment(&self, id: &str, environment: &str) -> Result<(), String> {
        let row = self.row(id)?;
        let tx = self.conn.unchecked_transaction().map_err(sql)?;
        let cat_name = match &row.category_id {
            Some(c) => self.category_name(&tx, c)?,
            None => crate::taxonomy::UNCATEGORIZED.to_string(),
        };
        let (env_id, cat_id) = self.place(&tx, environment, &cat_name)?;
        tx.execute(
            "UPDATE items SET environment_id=?1, category_id=?2, updated_at=?3 WHERE id=?4",
            params![env_id, cat_id, now_ms(), id],
        )
        .map_err(sql)?;
        tx.commit().map_err(sql)
    }

    /// Stamp a live Item as used at `now`: `last_used_at` and `use_count`.
    /// Not an edit, so `updated_at` stays.
    pub(crate) fn record_use(&self, id: &str, now: i64) -> Result<(), String> {
        self.conn
            .execute(
                "UPDATE items SET last_used_at=?1, use_count=use_count+1 \
                 WHERE id=?2 AND deleted_at IS NULL",
                params![now, id],
            )
            .map_err(sql)?;
        Ok(())
    }

    /// Edit an Item. `value` replaces a text Item's body (ignored for files).
    /// `authorized` says the Confidential gate passed; a Confidential item is
    /// refused without it (see `Core::update_item`).
    ///
    /// Every ciphertext is bound to the confidential flag, so changing it
    /// re-encrypts the label, body or file metadata, and the blob. A new blob
    /// is written under a new name and swapped in by the commit; the caller
    /// deletes the returned old blob name afterwards.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn update_item(
        &self,
        id: &str,
        label: &str,
        category: &str,
        environment: &str,
        confidential: bool,
        value: Option<&str>,
        authorized: bool,
    ) -> Result<Option<String>, String> {
        let row = self.row(id)?;
        if row.confidential && !authorized {
            return Err(format!("item {id} is confidential: unlock it to edit"));
        }
        let kind = aad_kind(&row.kind);
        let nb = |f| Binding::item(id, f, confidential, kind);
        let label_ct = self.s.seal(&nb(field::LABEL), label.as_bytes())?;
        let flag_changed = row.confidential != confidential;

        let mut body_ct = row.body.clone();
        let mut size: Option<i64> = None;
        if row.kind == Kind::Text {
            let body = match value {
                Some(v) => Some(v.as_bytes().to_vec()),
                None if flag_changed => {
                    Some(self.decrypt_field(id, &row, field::BODY, &row.body)?)
                }
                None => None,
            };
            if let Some(body) = body {
                size = Some(body.len() as i64);
                body_ct = Some(self.s.seal(&nb(field::BODY), &body)?);
            }
        }

        let mut meta_ct = row.file_meta.clone();
        let mut new_blob: Option<String> = None;
        let mut mime_cols: Option<(Option<String>, Option<&str>)> = None;
        if row.kind == Kind::File && flag_changed {
            let meta_pt = self.decrypt_field(id, &row, field::FILE_META, &row.file_meta)?;
            let meta: FileMeta = serde_json::from_slice(&meta_pt).map_err(|e| e.to_string())?;
            meta_ct = Some(self.s.seal(&nb(field::FILE_META), &meta_pt)?);
            mime_cols = Some(if confidential {
                (None, None)
            } else {
                let ct = file_content_type(&meta.mime);
                (Some(meta.mime), Some(ct))
            });
            let old = row
                .blob_name
                .as_deref()
                .ok_or_else(|| format!("item {id} has no file"))?;
            let (name, _) = self.s.rebind_blob(
                old,
                &Binding::item(id, field::FILE, row.confidential, kind),
                &nb(field::FILE),
            )?;
            new_blob = Some(name);
        }

        let res = (|| {
            let tx = self.conn.unchecked_transaction().map_err(sql)?;
            let (env_id, cat_id) = self.place(&tx, environment, category)?;
            tx.execute(
                "UPDATE items SET label=?1, category_id=?2, environment_id=?3, confidential=?4, \
                 body=?5, file_meta=?6, updated_at=?7 WHERE id=?8",
                params![
                    label_ct,
                    cat_id,
                    env_id,
                    confidential as i64,
                    body_ct,
                    meta_ct,
                    now_ms(),
                    id
                ],
            )
            .map_err(sql)?;
            if let Some(size) = size {
                tx.execute("UPDATE items SET size=?1 WHERE id=?2", params![size, id])
                    .map_err(sql)?;
            }
            if let Some((mime, ct)) = &mime_cols {
                tx.execute(
                    "UPDATE items SET mime=?1, content_type=?2 WHERE id=?3",
                    params![mime, ct, id],
                )
                .map_err(sql)?;
            }
            if let Some(name) = &new_blob {
                tx.execute(
                    "UPDATE items SET blob_name=?1 WHERE id=?2",
                    params![name, id],
                )
                .map_err(sql)?;
            }
            tx.commit().map_err(sql)
        })();
        match res {
            Ok(()) => Ok(new_blob.and(row.blob_name)),
            Err(e) => {
                if let Some(name) = &new_blob {
                    let _ = blobs::delete(self.blob_dir(), name);
                }
                Err(e)
            }
        }
    }
}

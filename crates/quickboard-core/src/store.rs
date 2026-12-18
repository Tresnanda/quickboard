//! The Item store over the format-v2 schema (see [`crate::migrate`]).
//!
//! Plaintext columns are ids, timestamps (milliseconds), flags, sizes and
//! kinds; the label, the text body and the file metadata are v2 ciphertexts
//! bound to their row. Category and Environment names stay plaintext until
//! M1c moves them into their own encrypted tables.
//!
//! A deleted Item is a tombstone: `deleted_at` is set and every ciphertext and
//! name is cleared. Its blob is removed by the caller after the commit.

use std::collections::HashSet;
use std::io::Read;
use std::path::{Path, PathBuf};

use rusqlite::{params, Connection, OptionalExtension};
use zeroize::Zeroizing;

use crate::blobs::{self, BlobReader};
use crate::crypto::{field, open, seal, AadKind, Binding, DataKey, KeyId};
use crate::fsutil::now_ms;
use crate::model::{FileInfo, Item, Kind};

pub(crate) struct Store {
    conn: Connection,
    key: Zeroizing<DataKey>,
    key_id: KeyId,
    blob_dir: PathBuf,
}

fn sql(e: rusqlite::Error) -> String {
    e.to_string()
}

fn kind_of(s: &str) -> Kind {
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
struct Row {
    kind: Kind,
    confidential: bool,
    body: Option<Vec<u8>>,
    file_meta: Option<Vec<u8>>,
    blob_name: Option<String>,
}

impl Store {
    pub(crate) fn new(conn: Connection, key: DataKey, key_id: KeyId, blob_dir: PathBuf) -> Self {
        Store {
            conn,
            key: Zeroizing::new(key),
            key_id,
            blob_dir,
        }
    }

    pub(crate) fn key(&self) -> &DataKey {
        &self.key
    }

    pub(crate) fn key_id(&self) -> KeyId {
        self.key_id
    }

    pub(crate) fn blob_dir(&self) -> &Path {
        &self.blob_dir
    }

    fn seal(&self, b: &Binding, pt: &[u8]) -> Result<Vec<u8>, String> {
        seal(&self.key, self.key_id, b, pt)
    }

    fn open(&self, b: &Binding, ct: &[u8]) -> Result<Vec<u8>, String> {
        open(&self.key, self.key_id, b, ct).map_err(|e| format!("item {}: {e}", b.item_id))
    }

    fn row(&self, id: &str) -> Result<Row, String> {
        self.conn
            .query_row(
                "SELECT kind, confidential, body, file_meta, blob_name FROM items \
                 WHERE id=?1 AND deleted_at IS NULL",
                [id],
                |r| {
                    Ok(Row {
                        kind: kind_of(&r.get::<_, String>(0)?),
                        confidential: r.get::<_, i64>(1)? != 0,
                        body: r.get(2)?,
                        file_meta: r.get(3)?,
                        blob_name: r.get(4)?,
                    })
                },
            )
            .optional()
            .map_err(sql)?
            .ok_or_else(|| format!("item {id} not found"))
    }

    fn decrypt_field(
        &self,
        id: &str,
        row: &Row,
        name: &str,
        ct: &Option<Vec<u8>>,
    ) -> Result<Vec<u8>, String> {
        let ct = ct
            .as_deref()
            .ok_or_else(|| format!("item {id}: no {name}"))?;
        self.open(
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
        let id = uuid::Uuid::new_v4().to_string();
        let b = |f| Binding::item(&id, f, confidential, AadKind::Text);
        let label_ct = self.seal(&b(field::LABEL), label.as_bytes())?;
        let body_ct = self.seal(&b(field::BODY), value.as_bytes())?;
        let now = now_ms();
        self.conn
            .execute(
                "INSERT INTO items (id, kind, confidential, pinned, label, category, environment, body, \
                 size, created_at, updated_at, last_used_at, use_count) \
                 VALUES (?1, 'Text', ?2, 0, ?3, ?4, ?5, ?6, ?7, ?8, ?8, ?8, 0)",
                params![
                    id,
                    confidential as i64,
                    label_ct,
                    category,
                    environment,
                    body_ct,
                    value.len() as i64,
                    now
                ],
            )
            .map_err(sql)?;
        Ok(id)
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
        let id = uuid::Uuid::new_v4().to_string();
        let b = |f| Binding::item(&id, f, confidential, AadKind::File);
        let blob_name = blobs::new_name();
        let size = blobs::write(
            &self.blob_dir,
            &blob_name,
            &self.key,
            self.key_id,
            &b(field::FILE),
            src,
        )?;
        let res = (|| {
            let meta = serde_json::to_vec(&FileMeta {
                filename: filename.to_string(),
                mime: mime.to_string(),
            })
            .map_err(|e| e.to_string())?;
            let label_ct = self.seal(&b(field::LABEL), label.as_bytes())?;
            let meta_ct = self.seal(&b(field::FILE_META), &meta)?;
            let (mime_col, ct_col) = if confidential {
                (None, None)
            } else {
                (Some(mime), Some(file_content_type(mime)))
            };
            let now = now_ms();
            self.conn
                .execute(
                    "INSERT INTO items (id, kind, confidential, pinned, label, category, environment, \
                     file_meta, blob_name, content_type, mime, size, created_at, updated_at, \
                     last_used_at, use_count) \
                     VALUES (?1, 'File', ?2, 0, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?11, ?11, 0)",
                    params![
                        id,
                        confidential as i64,
                        label_ct,
                        category,
                        environment,
                        meta_ct,
                        blob_name,
                        ct_col,
                        mime_col,
                        size as i64,
                        now
                    ],
                )
                .map_err(sql)
        })();
        if let Err(e) = res {
            let _ = blobs::delete(&self.blob_dir, &blob_name);
            return Err(e);
        }
        Ok(id)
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
        let reader = BlobReader::open(
            &self.blob_dir,
            name,
            &self.key,
            self.key_id,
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
        let mut stmt = self
            .conn
            .prepare(
                "SELECT id, kind, confidential, pinned, label, category, environment, mime, \
                 created_at, updated_at, last_used_at, use_count \
                 FROM items WHERE deleted_at IS NULL",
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
                        category: r.get::<_, Option<String>>(5)?.unwrap_or_default(),
                        environment: r.get::<_, Option<String>>(6)?.unwrap_or_default(),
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
            item.label = String::from_utf8(self.open(&b, &ct)?).map_err(|e| e.to_string())?;
            items.push(item);
        }
        Ok(items)
    }

    pub(crate) fn set_pinned(&self, id: &str, pinned: bool) -> Result<(), String> {
        self.update_live(
            "UPDATE items SET pinned=?1, updated_at=?2 WHERE id=?3 AND deleted_at IS NULL",
            params![pinned as i64, now_ms(), id],
        )
    }

    /// Tombstone `id` and return its blob name, which the caller deletes after
    /// this commit.
    pub(crate) fn delete(&self, id: &str) -> Result<Option<String>, String> {
        let row = self.row(id)?;
        let now = now_ms();
        self.conn
            .execute(
                "UPDATE items SET deleted_at=?1, updated_at=?1, label=NULL, body=NULL, file_meta=NULL, \
                 blob_name=NULL, content_type=NULL, mime=NULL, size=NULL, category=NULL, \
                 environment=NULL WHERE id=?2",
                params![now, id],
            )
            .map_err(sql)?;
        Ok(row.blob_name)
    }

    /// Names of every blob a live Item references.
    pub(crate) fn live_blob_names(&self) -> Result<HashSet<String>, String> {
        let mut stmt = self
            .conn
            .prepare(
                "SELECT blob_name FROM items WHERE deleted_at IS NULL AND blob_name IS NOT NULL",
            )
            .map_err(sql)?;
        let names = stmt
            .query_map([], |r| r.get::<_, String>(0))
            .map_err(sql)?
            .collect::<Result<_, _>>()
            .map_err(sql)?;
        Ok(names)
    }

    pub(crate) fn list_categories(&self) -> Result<Vec<String>, String> {
        self.strings(
            "SELECT DISTINCT category FROM items WHERE deleted_at IS NULL ORDER BY category",
        )
    }

    pub(crate) fn list_environments(&self) -> Result<Vec<String>, String> {
        self.strings(
            "SELECT DISTINCT environment FROM items WHERE deleted_at IS NULL ORDER BY environment",
        )
    }

    fn strings(&self, q: &str) -> Result<Vec<String>, String> {
        let mut stmt = self.conn.prepare(q).map_err(sql)?;
        let rows = stmt.query_map([], |r| r.get::<_, String>(0)).map_err(sql)?;
        rows.collect::<Result<_, _>>().map_err(sql)
    }

    fn update_live(&self, q: &str, p: impl rusqlite::Params) -> Result<(), String> {
        self.conn.execute(q, p).map_err(sql)?;
        Ok(())
    }

    pub(crate) fn set_environment(&self, id: &str, environment: &str) -> Result<(), String> {
        self.update_live(
            "UPDATE items SET environment=?1, updated_at=?2 WHERE id=?3 AND deleted_at IS NULL",
            params![environment, now_ms(), id],
        )
    }

    /// Edit an Item. `value` replaces a text Item's body (ignored for files).
    ///
    /// Every ciphertext is bound to the confidential flag, so changing it
    /// re-encrypts the label, body or file metadata, and the blob. A new blob
    /// is written under a new name and swapped in by the commit; the caller
    /// deletes the returned old blob name afterwards.
    pub(crate) fn update_item(
        &mut self,
        id: &str,
        label: &str,
        category: &str,
        environment: &str,
        confidential: bool,
        value: Option<&str>,
    ) -> Result<Option<String>, String> {
        let row = self.row(id)?;
        let kind = aad_kind(&row.kind);
        let nb = |f| Binding::item(id, f, confidential, kind);
        let label_ct = self.seal(&nb(field::LABEL), label.as_bytes())?;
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
                body_ct = Some(self.seal(&nb(field::BODY), &body)?);
            }
        }

        let mut meta_ct = row.file_meta.clone();
        let mut new_blob: Option<String> = None;
        let mut mime_cols: Option<(Option<String>, Option<&str>)> = None;
        if row.kind == Kind::File && flag_changed {
            let meta_pt = self.decrypt_field(id, &row, field::FILE_META, &row.file_meta)?;
            let meta: FileMeta = serde_json::from_slice(&meta_pt).map_err(|e| e.to_string())?;
            meta_ct = Some(self.seal(&nb(field::FILE_META), &meta_pt)?);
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
            let mut reader = BlobReader::open(
                &self.blob_dir,
                old,
                &self.key,
                self.key_id,
                &Binding::item(id, field::FILE, row.confidential, kind),
            )?;
            let name = blobs::new_name();
            blobs::write(
                &self.blob_dir,
                &name,
                &self.key,
                self.key_id,
                &nb(field::FILE),
                &mut reader,
            )?;
            new_blob = Some(name);
        }

        let res = (|| {
            let tx = self.conn.transaction().map_err(sql)?;
            tx.execute(
                "UPDATE items SET label=?1, category=?2, environment=?3, confidential=?4, \
                 body=?5, file_meta=?6, updated_at=?7 WHERE id=?8",
                params![
                    label_ct,
                    category,
                    environment,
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
                    let _ = blobs::delete(&self.blob_dir, name);
                }
                Err(e)
            }
        }
    }

    /// Rename a Category. Scoped to one Environment when `environment` is
    /// `Some` (Categories are per-Environment); `None` renames it everywhere.
    pub(crate) fn rename_category(
        &self,
        old: &str,
        new: &str,
        environment: Option<&str>,
    ) -> Result<(), String> {
        match environment {
            Some(env) => self.update_live(
                "UPDATE items SET category=?1, updated_at=?2 \
                 WHERE category=?3 AND environment=?4 AND deleted_at IS NULL",
                params![new, now_ms(), old, env],
            ),
            None => self.update_live(
                "UPDATE items SET category=?1, updated_at=?2 WHERE category=?3 AND deleted_at IS NULL",
                params![new, now_ms(), old],
            ),
        }
    }

    /// Delete a Category non-destructively: its Items fall back to
    /// "Uncategorized". Scoped to one Environment when `environment` is `Some`.
    pub(crate) fn delete_category(
        &self,
        cat: &str,
        environment: Option<&str>,
    ) -> Result<(), String> {
        self.rename_category(cat, "Uncategorized", environment)
    }

    /// Rename an Environment: move every Item from the old name to the new one.
    pub(crate) fn rename_environment(&self, old: &str, new: &str) -> Result<(), String> {
        self.update_live(
            "UPDATE items SET environment=?1, updated_at=?2 WHERE environment=?3 AND deleted_at IS NULL",
            params![new, now_ms(), old],
        )
    }

    /// Delete an Environment non-destructively: its Items move to `reassign_to`.
    pub(crate) fn delete_environment(
        &self,
        environment: &str,
        reassign_to: &str,
    ) -> Result<(), String> {
        self.rename_environment(environment, reassign_to)
    }
}

use std::path::{Path, PathBuf};

use rusqlite::Connection;

use crate::crypto::{decrypt, encrypt, DataKey};
use crate::model::{now_unix, Item, Kind};

pub struct Store {
    conn: Connection,
    key: DataKey,
    blob_dir: PathBuf,
    // Encrypted clipboard-history buffer, one file next to the DB. Kept off the
    // webview's plaintext localStorage — it's the app's most sensitive data class.
    clips_path: PathBuf,
}

impl Store {
    pub fn open_in_memory(key: DataKey) -> Result<Self, String> {
        // Derive a unique temp dir so parallel tests don't collide.
        let blob_dir = std::env::temp_dir().join(format!("qb-blobs-{}", uuid::Uuid::new_v4()));
        // Keep the clips file inside the unique dir so parallel tests stay isolated.
        let clips_path = blob_dir.join("clips.enc");
        Self::init(
            Connection::open_in_memory().map_err(|e| e.to_string())?,
            key,
            blob_dir,
            clips_path,
        )
    }

    pub fn open(path: &str, key: DataKey) -> Result<Self, String> {
        // Derive blob_dir as a sibling "blobs" directory next to the db file, and the
        // clips buffer as a sibling file in the same app-data dir.
        let data_dir = Path::new(path)
            .parent()
            .unwrap_or_else(|| Path::new("."))
            .to_path_buf();
        let blob_dir = data_dir.join("blobs");
        let clips_path = data_dir.join("clips.enc");
        Self::init(
            Connection::open(path).map_err(|e| e.to_string())?,
            key,
            blob_dir,
            clips_path,
        )
    }

    fn init(
        conn: Connection,
        key: DataKey,
        blob_dir: PathBuf,
        clips_path: PathBuf,
    ) -> Result<Self, String> {
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS items(
               id TEXT PRIMARY KEY, label TEXT, kind TEXT, category TEXT,
               confidential INTEGER, pinned INTEGER, body BLOB,
               created_at INTEGER, updated_at INTEGER, last_used_at INTEGER, use_count INTEGER,
               environment TEXT NOT NULL DEFAULT 'Personal');",
        )
        .map_err(|e| e.to_string())?;
        // Migration: add `environment` to pre-existing tables; existing rows default to Personal.
        let has_env: bool = conn
            .prepare("SELECT 1 FROM pragma_table_info('items') WHERE name='environment'")
            .and_then(|mut s| s.exists([]))
            .map_err(|e| e.to_string())?;
        if !has_env {
            conn.execute(
                "ALTER TABLE items ADD COLUMN environment TEXT NOT NULL DEFAULT 'Personal'",
                [],
            )
            .map_err(|e| e.to_string())?;
        }
        Ok(Self {
            conn,
            key,
            blob_dir,
            clips_path,
        })
    }

    /// Persist the clipboard-history buffer (a JSON array) encrypted under the DEK.
    /// The whole buffer is re-encrypted with a fresh nonce on each save.
    pub fn save_clips(&self, json: &str) -> Result<(), String> {
        if let Some(parent) = self.clips_path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        let blob = encrypt(&self.key, json.as_bytes())?;
        std::fs::write(&self.clips_path, blob).map_err(|e| e.to_string())
    }

    /// Load + decrypt the clipboard-history buffer. Returns `"[]"` when no file
    /// exists yet (fresh install / history never enabled). A decrypt failure
    /// (tampering / wrong key) surfaces as `Err` so callers can degrade to empty.
    pub fn load_clips(&self) -> Result<String, String> {
        let blob = match std::fs::read(&self.clips_path) {
            Ok(b) => b,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok("[]".to_string()),
            Err(e) => return Err(e.to_string()),
        };
        let pt = decrypt(&self.key, &blob)?;
        String::from_utf8(pt).map_err(|e| e.to_string())
    }

    pub fn add_text(
        &self,
        label: &str,
        category: &str,
        environment: &str,
        confidential: bool,
        value: &str,
    ) -> Result<String, String> {
        self.add_text_at(
            label,
            category,
            environment,
            confidential,
            value,
            now_unix(),
        )
    }

    pub fn add_text_at(
        &self,
        label: &str,
        category: &str,
        environment: &str,
        confidential: bool,
        value: &str,
        now: i64,
    ) -> Result<String, String> {
        let id = uuid::Uuid::new_v4().to_string();
        let body = encrypt(&self.key, value.as_bytes())?;
        self.conn
            .execute(
                "INSERT INTO items (id,label,kind,category,confidential,pinned,body,created_at,updated_at,last_used_at,use_count,environment) \
                 VALUES(?1,?2,'Text',?3,?4,0,?5,?6,?6,?6,0,?7)",
                rusqlite::params![id, label, category, confidential as i64, body, now, environment],
            )
            .map_err(|e| e.to_string())?;
        Ok(id)
    }

    // Moved verbatim from the Tauri crate; M1b reshapes the Item API.
    #[allow(clippy::too_many_arguments)]
    pub fn add_file(
        &self,
        label: &str,
        category: &str,
        environment: &str,
        confidential: bool,
        filename: &str,
        mime: &str,
        bytes: &[u8],
    ) -> Result<String, String> {
        let id = uuid::Uuid::new_v4().to_string();
        crate::blobs::write_blob(&self.blob_dir, self.key, &id, bytes)?;
        let meta = serde_json::json!({ "filename": filename, "mime": mime, "size": bytes.len() });
        let body = crate::crypto::encrypt(&self.key, meta.to_string().as_bytes())?;
        let now = crate::model::now_unix();
        self.conn.execute(
            "INSERT INTO items (id,label,kind,category,confidential,pinned,body,created_at,updated_at,last_used_at,use_count,environment) \
             VALUES(?1,?2,'File',?3,?4,0,?5,?6,?6,?6,0,?7)",
            rusqlite::params![id, label, category, confidential as i64, body, now, environment],
        ).map_err(|e| e.to_string())?;
        Ok(id)
    }

    pub fn read_file_bytes(&self, id: &str) -> Result<(String, Vec<u8>), String> {
        let body: Vec<u8> = self
            .conn
            .query_row("SELECT body FROM items WHERE id=?1", [id], |r| r.get(0))
            .map_err(|e| e.to_string())?;
        let meta: serde_json::Value =
            serde_json::from_slice(&crate::crypto::decrypt(&self.key, &body)?)
                .map_err(|e| e.to_string())?;
        let filename = meta["filename"].as_str().unwrap_or("file").to_string();
        Ok((
            filename,
            crate::blobs::read_blob(&self.blob_dir, self.key, id)?,
        ))
    }

    /// Read a file's mime + decrypted bytes — for in-app display (image covers).
    pub fn read_file(&self, id: &str) -> Result<(String, String, Vec<u8>), String> {
        let body: Vec<u8> = self
            .conn
            .query_row("SELECT body FROM items WHERE id=?1", [id], |r| r.get(0))
            .map_err(|e| e.to_string())?;
        let meta: serde_json::Value =
            serde_json::from_slice(&crate::crypto::decrypt(&self.key, &body)?)
                .map_err(|e| e.to_string())?;
        let filename = meta["filename"].as_str().unwrap_or("file").to_string();
        let mime = meta["mime"]
            .as_str()
            .unwrap_or("application/octet-stream")
            .to_string();
        Ok((
            filename,
            mime,
            crate::blobs::read_blob(&self.blob_dir, self.key, id)?,
        ))
    }

    pub fn set_pinned(&self, id: &str, pinned: bool) -> Result<(), String> {
        self.conn
            .execute(
                "UPDATE items SET pinned=?1, updated_at=?2 WHERE id=?3",
                rusqlite::params![pinned as i64, now_unix(), id],
            )
            .map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn delete(&self, id: &str) -> Result<(), String> {
        self.conn
            .execute("DELETE FROM items WHERE id=?1", [id])
            .map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn touch_used(&self, id: &str) -> Result<(), String> {
        self.conn
            .execute(
                "UPDATE items SET last_used_at=?1, use_count=use_count+1 WHERE id=?2",
                rusqlite::params![now_unix(), id],
            )
            .map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn list(&self) -> Result<Vec<Item>, String> {
        let mut stmt = self
            .conn
            .prepare(
                "SELECT id,label,kind,category,confidential,pinned,created_at,updated_at,last_used_at,use_count,environment,body FROM items",
            )
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map([], |r| {
                let kind_str: String = r.get(2)?;
                let kind = if kind_str == "File" {
                    Kind::File
                } else {
                    Kind::Text
                };
                let body: Vec<u8> = r.get(11)?;
                Ok((
                    Item {
                        id: r.get(0)?,
                        label: r.get(1)?,
                        kind,
                        category: r.get(3)?,
                        confidential: r.get::<_, i64>(4)? != 0,
                        pinned: r.get::<_, i64>(5)? != 0,
                        created_at: r.get(6)?,
                        updated_at: r.get(7)?,
                        last_used_at: r.get(8)?,
                        use_count: r.get(9)?,
                        environment: r.get(10)?,
                        mime: None,
                    },
                    body,
                ))
            })
            .map_err(|e| e.to_string())?;
        let mut items = Vec::new();
        for row in rows {
            let (mut item, body) = row.map_err(|e| e.to_string())?;
            // Surface the stored mime for non-confidential files so the UI can classify
            // images by their real type, not just the title's extension. The file's
            // metadata (filename/mime/size) lives in the encrypted `body`; confidential
            // metas are left alone (not bulk-decrypted) and fall back to other signals.
            if item.kind == Kind::File && !item.confidential {
                if let Ok(pt) = crate::crypto::decrypt(&self.key, &body) {
                    if let Ok(meta) = serde_json::from_slice::<serde_json::Value>(&pt) {
                        item.mime = meta["mime"].as_str().map(|s| s.to_string());
                    }
                }
            }
            items.push(item);
        }
        Ok(items)
    }

    pub fn get_text(&self, id: &str) -> Result<String, String> {
        let body: Vec<u8> = self
            .conn
            .query_row("SELECT body FROM items WHERE id=?1", [id], |r| r.get(0))
            .map_err(|e| e.to_string())?;
        let pt = decrypt(&self.key, &body)?;
        String::from_utf8(pt).map_err(|e| e.to_string())
    }

    /// Whether an item is flagged confidential — a cheap metadata lookup used to
    /// decide if a Touch ID gate is required before decrypting / releasing it.
    pub fn is_confidential(&self, id: &str) -> Result<bool, String> {
        self.conn
            .query_row("SELECT confidential FROM items WHERE id=?1", [id], |r| {
                r.get::<_, i64>(0)
            })
            .map(|v| v != 0)
            .map_err(|e| e.to_string())
    }

    pub fn list_categories(&self) -> Result<Vec<String>, String> {
        let mut stmt = self
            .conn
            .prepare("SELECT DISTINCT category FROM items ORDER BY category")
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map([], |r| r.get::<_, String>(0))
            .map_err(|e| e.to_string())?;
        rows.collect::<Result<_, _>>().map_err(|e| e.to_string())
    }

    pub fn list_environments(&self) -> Result<Vec<String>, String> {
        let mut stmt = self
            .conn
            .prepare("SELECT DISTINCT environment FROM items ORDER BY environment")
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map([], |r| r.get::<_, String>(0))
            .map_err(|e| e.to_string())?;
        rows.collect::<Result<_, _>>().map_err(|e| e.to_string())
    }

    pub fn set_environment(&self, id: &str, environment: &str) -> Result<(), String> {
        self.conn
            .execute(
                "UPDATE items SET environment=?1, updated_at=?2 WHERE id=?3",
                rusqlite::params![environment, now_unix(), id],
            )
            .map_err(|e| e.to_string())?;
        Ok(())
    }

    /// Edit an item's metadata; `value` re-encrypts the body for text items
    /// (pass None for files / to leave the body unchanged).
    pub fn update_item(
        &self,
        id: &str,
        label: &str,
        category: &str,
        environment: &str,
        confidential: bool,
        value: Option<&str>,
    ) -> Result<(), String> {
        self.conn
            .execute(
                "UPDATE items SET label=?1, category=?2, environment=?3, confidential=?4, updated_at=?5 WHERE id=?6",
                rusqlite::params![label, category, environment, confidential as i64, now_unix(), id],
            )
            .map_err(|e| e.to_string())?;
        if let Some(v) = value {
            let body = encrypt(&self.key, v.as_bytes())?;
            self.conn
                .execute(
                    "UPDATE items SET body=?1 WHERE id=?2",
                    rusqlite::params![body, id],
                )
                .map_err(|e| e.to_string())?;
        }
        Ok(())
    }

    /// Rename a folder = relabel every item that carries the old category.
    /// Rename a folder. Scoped to one environment when `environment` is `Some`
    /// (categories are per-workspace); `None` renames it everywhere.
    pub fn rename_category(
        &self,
        old: &str,
        new: &str,
        environment: Option<&str>,
    ) -> Result<(), String> {
        let res = match environment {
            Some(env) => self.conn.execute(
                "UPDATE items SET category=?1, updated_at=?2 WHERE category=?3 AND environment=?4",
                rusqlite::params![new, now_unix(), old, env],
            ),
            None => self.conn.execute(
                "UPDATE items SET category=?1, updated_at=?2 WHERE category=?3",
                rusqlite::params![new, now_unix(), old],
            ),
        };
        res.map_err(|e| e.to_string())?;
        Ok(())
    }

    /// Delete a folder non-destructively: its items fall back to "Uncategorized".
    /// Scoped to one environment when `environment` is `Some`.
    pub fn delete_category(&self, cat: &str, environment: Option<&str>) -> Result<(), String> {
        let res = match environment {
            Some(env) => self.conn.execute(
                "UPDATE items SET category='Uncategorized', updated_at=?1 WHERE category=?2 AND environment=?3",
                rusqlite::params![now_unix(), cat, env],
            ),
            None => self.conn.execute(
                "UPDATE items SET category='Uncategorized', updated_at=?1 WHERE category=?2",
                rusqlite::params![now_unix(), cat],
            ),
        };
        res.map_err(|e| e.to_string())?;
        Ok(())
    }

    /// Rename an environment = move every item from the old name to the new one.
    pub fn rename_environment(&self, old: &str, new: &str) -> Result<(), String> {
        self.conn
            .execute(
                "UPDATE items SET environment=?1, updated_at=?2 WHERE environment=?3",
                rusqlite::params![new, now_unix(), old],
            )
            .map_err(|e| e.to_string())?;
        Ok(())
    }

    /// Delete an environment non-destructively: its items move to `reassign_to`.
    pub fn delete_environment(&self, environment: &str, reassign_to: &str) -> Result<(), String> {
        self.conn
            .execute(
                "UPDATE items SET environment=?1, updated_at=?2 WHERE environment=?3",
                rusqlite::params![reassign_to, now_unix(), environment],
            )
            .map_err(|e| e.to_string())?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::crypto::new_key;

    /// The one piece of stateful upgrade logic: a pre-`environment` database
    /// (created by an older build) must open cleanly, gain the column, and
    /// backfill existing rows with 'Personal' — an existing user's data survives
    /// the schema migration.
    #[test]
    fn migration_adds_environment_column_to_legacy_table() {
        let conn = Connection::open_in_memory().unwrap();
        conn.execute_batch(
            "CREATE TABLE items(
               id TEXT PRIMARY KEY, label TEXT, kind TEXT, category TEXT,
               confidential INTEGER, pinned INTEGER, body BLOB,
               created_at INTEGER, updated_at INTEGER, last_used_at INTEGER, use_count INTEGER);
             INSERT INTO items(id, label, kind, category, confidential, pinned, body,
               created_at, updated_at, last_used_at, use_count)
             VALUES ('legacy-1', 'Old note', 'Text', 'Uncategorized', 0, 0, x'00',
               1700000000, 1700000000, 1700000000, 0);",
        )
        .unwrap();
        let blob_dir = std::env::temp_dir().join(format!("qb-blobs-{}", uuid::Uuid::new_v4()));
        let clips_path = blob_dir.join("clips.enc");
        let store = Store::init(conn, new_key(), blob_dir, clips_path).unwrap();
        let items = store.list().unwrap();
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].environment, "Personal"); // backfilled by the migration
    }

    #[test]
    fn add_then_list_and_decrypt() {
        let key = new_key();
        let store = Store::open_in_memory(key).unwrap();
        let id = store
            .add_text("BCA IBAN", "Finance", "Personal", false, "ID1234567890")
            .unwrap();
        let items = store.list().unwrap();
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].label, "BCA IBAN");
        assert_eq!(store.get_text(&id).unwrap(), "ID1234567890"); // decrypts
    }

    #[test]
    fn timestamps_are_set_and_update_pins() {
        let s = Store::open_in_memory(crate::crypto::new_key()).unwrap();
        let id = s
            .add_text_at(
                "Plate",
                "Home",
                "Personal",
                false,
                "B1234XYZ",
                1_700_000_000,
            )
            .unwrap();
        let items = s.list().unwrap();
        assert_eq!(items[0].created_at, 1_700_000_000);
        assert!(!items[0].pinned);
        s.set_pinned(&id, true).unwrap();
        assert!(s.list().unwrap()[0].pinned);
        s.delete(&id).unwrap();
        assert_eq!(s.list().unwrap().len(), 0);
    }

    #[test]
    fn add_file_lists_as_file_and_reads_back() {
        let s = Store::open_in_memory(crate::crypto::new_key()).unwrap();
        let id = s
            .add_file(
                "KTP",
                "Identity",
                "Personal",
                true,
                "ktp.png",
                "image/png",
                b"PNGBYTES",
            )
            .unwrap();
        let it = &s.list().unwrap()[0];
        assert!(matches!(it.kind, crate::model::Kind::File));
        let (name, bytes) = s.read_file_bytes(&id).unwrap();
        assert_eq!(name, "ktp.png");
        assert_eq!(bytes, b"PNGBYTES");
    }

    #[test]
    fn list_exposes_mime_for_nonconfidential_files() {
        let s = Store::open_in_memory(crate::crypto::new_key()).unwrap();
        s.add_file(
            "Logo",
            "Brand",
            "Personal",
            false,
            "logo.png",
            "image/png",
            b"PNG",
        )
        .unwrap();
        let items = s.list().unwrap();
        assert_eq!(items[0].mime.as_deref(), Some("image/png"));
    }

    #[test]
    fn clips_round_trip_through_encrypted_file() {
        let s = Store::open_in_memory(new_key()).unwrap();
        let json = r#"[{"id":"a","kind":"text","value":"secret","label":"secret","ts":1}]"#;
        s.save_clips(json).unwrap();
        assert_eq!(s.load_clips().unwrap(), json);
    }

    #[test]
    fn load_clips_defaults_to_empty_array_when_missing() {
        let s = Store::open_in_memory(new_key()).unwrap();
        assert_eq!(s.load_clips().unwrap(), "[]");
    }

    #[test]
    fn tampered_clips_ciphertext_fails_to_decrypt() {
        let s = Store::open_in_memory(new_key()).unwrap();
        s.save_clips(r#"[{"id":"a"}]"#).unwrap();
        // Flip a byte in the on-disk ciphertext; GCM auth must reject it.
        let mut blob = std::fs::read(&s.clips_path).unwrap();
        let n = blob.len() - 1;
        blob[n] ^= 0xff;
        std::fs::write(&s.clips_path, blob).unwrap();
        assert!(s.load_clips().is_err());
    }

    /// A confidential item stored via the real Store reports `is_confidential == true`,
    /// so the Confidential gate actually engages. Guards against a regression where
    /// the flag stops round-tripping and every item silently becomes
    /// non-confidential (which would bypass the prompt).
    #[test]
    fn confidential_flag_round_trips_through_store() {
        let store = Store::open_in_memory(new_key()).unwrap();
        let id = store
            .add_text("KTP number", "Identity", "Personal", true, "1234567890")
            .unwrap();
        assert_eq!(store.is_confidential(&id), Ok(true));

        let plain = store
            .add_text("Nickname", "Personal", "Personal", false, "hi")
            .unwrap();
        assert_eq!(store.is_confidential(&plain), Ok(false));
    }

    #[test]
    fn list_omits_mime_for_text_and_confidential() {
        let s = Store::open_in_memory(crate::crypto::new_key()).unwrap();
        s.add_text("Note", "Home", "Personal", false, "hello")
            .unwrap();
        s.add_file(
            "KTP",
            "Identity",
            "Personal",
            true,
            "ktp.png",
            "image/png",
            b"PNG",
        )
        .unwrap();
        for it in s.list().unwrap() {
            assert_eq!(it.mime, None);
        }
    }
}

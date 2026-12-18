//! Opening the database: the data probe, the key check, the snapshot and the
//! numbered schema migrations (ADR 0005).
//!
//! The schema version is SQLite's `PRAGMA user_version`:
//!
//! - `0`: v0.2.5 (format v1), or an empty database.
//! - `2`: format v2 (this module's [`SCHEMA_V2`]).
//!
//! Before any pending migration runs on a folder that holds data, the whole
//! folder is copied into a sibling `<folder>.backup-v<from>-<ms>` folder.
//! Each migration commits its schema change and `user_version` in one
//! transaction. File work that can't be in the transaction (re-encrypting
//! blobs and `clips.enc`) is written beside the old files under new names
//! first; the commit is what switches over. See [`to_v2`] for the crash-safety
//! argument.

use std::collections::HashSet;
use std::io::Cursor;
use std::path::{Path, PathBuf};

use rusqlite::{params, Connection, OptionalExtension};

use crate::blobs;
use crate::crypto::{field, open, seal, v1_decrypt, AadKind, Binding, DataKey, KeyId};
use crate::failpoint;
use crate::fsutil::{self, now_ms};
use crate::history;
use crate::store::{file_content_type, FileMeta};

pub(crate) const DB_FILE: &str = "quickboard.db";
pub(crate) const BLOB_DIR: &str = "blobs";
/// The schema this build reads and writes.
pub(crate) const SCHEMA_VERSION: i64 = 2;
const KEY_CHECK_PLAINTEXT: &[u8] = b"quickboard key check v2";

/// The format-v2 schema. `meta` holds exactly one row. `category` and
/// `environment` stay plaintext names until M1c; everything else that names
/// content is a ciphertext (`label`, `body`, `file_meta`).
pub(crate) const SCHEMA_V2: &str = "
CREATE TABLE meta(
  id INTEGER PRIMARY KEY CHECK (id = 1),
  key_id BLOB NOT NULL,
  key_check BLOB NOT NULL,
  created_at INTEGER NOT NULL
);
CREATE TABLE items(
  id TEXT PRIMARY KEY NOT NULL,
  kind TEXT NOT NULL CHECK (kind IN ('Text', 'File')),
  confidential INTEGER NOT NULL DEFAULT 0,
  pinned INTEGER NOT NULL DEFAULT 0,
  label BLOB,
  category TEXT,
  environment TEXT,
  body BLOB,
  file_meta BLOB,
  blob_name TEXT,
  content_type TEXT,
  mime TEXT,
  size INTEGER,
  created_at INTEGER NOT NULL,
  updated_at INTEGER NOT NULL,
  last_used_at INTEGER NOT NULL,
  use_count INTEGER NOT NULL DEFAULT 0,
  deleted_at INTEGER
);
CREATE INDEX items_live ON items(deleted_at);
";

/// Why the database could not be brought up. Mapped onto
/// [`crate::OpenError`] by `Core::open`.
pub(crate) enum DbError {
    WrongKey,
    Store(String),
    Migration {
        from: i64,
        to: i64,
        message: String,
        backup: Option<PathBuf>,
    },
}

fn sql(e: rusqlite::Error) -> String {
    e.to_string()
}

fn table_exists(conn: &Connection, name: &str) -> Result<bool, String> {
    conn.prepare("SELECT 1 FROM sqlite_master WHERE type='table' AND name=?1")
        .and_then(|mut s| s.exists([name]))
        .map_err(sql)
}

fn column_exists(conn: &Connection, table: &str, col: &str) -> Result<bool, String> {
    conn.prepare("SELECT 1 FROM pragma_table_info(?1) WHERE name=?2")
        .and_then(|mut s| s.exists([table, col]))
        .map_err(sql)
}

fn user_version(conn: &Connection) -> Result<i64, String> {
    conn.query_row("PRAGMA user_version", [], |r| r.get(0))
        .map_err(sql)
}

fn dir_has_entries(dir: &Path) -> bool {
    std::fs::read_dir(dir)
        .map(|mut it| it.next().is_some())
        .unwrap_or(false)
}

/// Whether `data_dir` already holds Quickboard data, decided without creating
/// or writing anything: a `meta` row (format v2), any legacy Item row, any
/// blob, or a Clipboard history file. The key provider can't tell a first
/// run from a lost key; this can.
pub(crate) fn has_data(data_dir: &Path) -> Result<bool, String> {
    let db = data_dir.join(DB_FILE);
    if db.exists() {
        // Read-write without create: a read-only open can fail on a WAL
        // database whose -shm file is gone. Nothing is written.
        let conn = Connection::open_with_flags(&db, rusqlite::OpenFlags::SQLITE_OPEN_READ_WRITE)
            .map_err(sql)?;
        if table_exists(&conn, "meta")? {
            return Ok(true);
        }
        if table_exists(&conn, "items")? {
            let n: i64 = conn
                .query_row("SELECT COUNT(*) FROM items", [], |r| r.get(0))
                .map_err(sql)?;
            if n > 0 {
                return Ok(true);
            }
        }
    }
    Ok(dir_has_entries(&data_dir.join(BLOB_DIR))
        || data_dir.join(history::FILE).exists()
        || data_dir.join(history::MIGRATED).exists())
}

/// Open `quickboard.db`, check `key` against it, snapshot and migrate it to
/// [`SCHEMA_VERSION`], and finish any file swap a crash interrupted. Returns
/// the connection (WAL mode) and the key id.
pub(crate) fn open_db(
    data_dir: &Path,
    key: &DataKey,
    had_data: bool,
) -> Result<(Connection, KeyId), DbError> {
    let mut conn = Connection::open(data_dir.join(DB_FILE)).map_err(|e| DbError::Store(sql(e)))?;
    // Zero the content of deleted rows and dropped tables, so a tombstone or
    // the migrated-away v0.2.5 table leaves no old plaintext in free pages.
    conn.pragma_update(None, "secure_delete", "ON")
        .map_err(|e| DbError::Store(sql(e)))?;
    let from = user_version(&conn).map_err(DbError::Store)?;
    if from > SCHEMA_VERSION {
        return Err(DbError::Store(format!(
            "the data was written by a newer Quickboard (schema {from}, this build reads {SCHEMA_VERSION})"
        )));
    }

    // The key must open the existing data before anything is written.
    let key_ok = if from >= 2 {
        let (key_id, check) = read_meta(&conn).map_err(DbError::Store)?;
        verify_key_check(key, key_id, &check)
    } else {
        verify_legacy_key(&conn, data_dir, key).map_err(DbError::Store)?
    };
    if !key_ok {
        return Err(DbError::WrongKey);
    }

    if from < SCHEMA_VERSION {
        // A crashed earlier attempt may have left a converted clips file;
        // the old state is current, so it is stale.
        let _ = std::fs::remove_file(data_dir.join(history::MIGRATED));
        let backup = if had_data {
            Some(
                snapshot(&conn, data_dir, from).map_err(|message| DbError::Migration {
                    from,
                    to: SCHEMA_VERSION,
                    message: format!("could not snapshot the data folder: {message}"),
                    backup: None,
                })?,
            )
        } else {
            None
        };
        run_migrations(&mut conn, data_dir, key, from).map_err(|message| DbError::Migration {
            from,
            to: SCHEMA_VERSION,
            message,
            backup,
        })?;
        // Rebuild the file without the old pages. Not needed for correctness,
        // so a failure here is not a migration failure.
        let _ = conn.execute_batch("VACUUM;");
    }

    finish_pending(data_dir).map_err(DbError::Store)?;
    conn.pragma_update(None, "journal_mode", "WAL")
        .map_err(|e| DbError::Store(sql(e)))?;
    conn.pragma_update(None, "synchronous", "FULL")
        .map_err(|e| DbError::Store(sql(e)))?;
    let (key_id, _) = read_meta(&conn).map_err(DbError::Store)?;
    Ok((conn, key_id))
}

fn read_meta(conn: &Connection) -> Result<(KeyId, Vec<u8>), String> {
    let (id, check): (Vec<u8>, Vec<u8>) = conn
        .query_row("SELECT key_id, key_check FROM meta WHERE id=1", [], |r| {
            Ok((r.get(0)?, r.get(1)?))
        })
        .optional()
        .map_err(sql)?
        .ok_or("the meta row is missing")?;
    let key_id = KeyId::from_slice(&id).ok_or("the stored key id is malformed")?;
    Ok((key_id, check))
}

fn key_check_binding() -> Binding<'static> {
    Binding::standalone(field::KEY_CHECK)
}

fn verify_key_check(key: &DataKey, key_id: KeyId, check: &[u8]) -> bool {
    open(key, key_id, &key_check_binding(), check)
        .map(|pt| pt == KEY_CHECK_PLAINTEXT)
        .unwrap_or(false)
}

/// v0.2.5 has no key check: the key is right if it opens any stored body, or
/// the Clipboard history file when there are no Items. Nothing to check means
/// nothing to lose.
fn verify_legacy_key(conn: &Connection, data_dir: &Path, key: &DataKey) -> Result<bool, String> {
    let mut checked = false;
    if table_exists(conn, "items")? {
        let mut stmt = conn
            .prepare("SELECT body FROM items WHERE body IS NOT NULL")
            .map_err(sql)?;
        let mut rows = stmt.query([]).map_err(sql)?;
        while let Some(r) = rows.next().map_err(sql)? {
            let body: Vec<u8> = r.get(0).map_err(sql)?;
            if v1_decrypt(key, &body).is_ok() {
                return Ok(true);
            }
            checked = true;
        }
    }
    if checked {
        return Ok(false);
    }
    match std::fs::read(data_dir.join(history::FILE)) {
        Ok(ct) => Ok(v1_decrypt(key, &ct).is_ok()),
        Err(_) => Ok(true),
    }
}

/// Finish what a crash after a migration commit left undone: put the
/// converted Clipboard history in place. Only called at the current schema.
fn finish_pending(data_dir: &Path) -> Result<(), String> {
    let migrated = data_dir.join(history::MIGRATED);
    if migrated.exists() {
        fsutil::durable_rename(&migrated, &data_dir.join(history::FILE))
            .map_err(|e| format!("could not finish the clipboard history upgrade: {e}"))?;
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// Snapshot
// ---------------------------------------------------------------------------

/// Copy the whole data folder into `<parent>/<name>.backup-v<from>-<ms>`.
/// The database is copied with `VACUUM INTO` (consistent whatever the journal
/// mode); every other file is copied and synced. The copy is built under a
/// `.partial` name and renamed when complete, so a crash never leaves a
/// half-written folder that looks like a backup.
fn snapshot(conn: &Connection, data_dir: &Path, from: i64) -> Result<PathBuf, String> {
    let parent = data_dir
        .parent()
        .ok_or("the data folder has no parent folder")?;
    let name = data_dir
        .file_name()
        .ok_or("the data folder has no name")?
        .to_string_lossy()
        .to_string();
    let prefix = format!("{name}.backup-");
    if let Ok(entries) = std::fs::read_dir(parent) {
        for e in entries.flatten() {
            let n = e.file_name().to_string_lossy().to_string();
            if n.starts_with(&prefix) && n.ends_with(".partial") {
                let _ = std::fs::remove_dir_all(e.path());
            }
        }
    }
    let done = parent.join(format!("{prefix}v{from}-{}", now_ms()));
    let partial = PathBuf::from(format!("{}.partial", done.display()));
    std::fs::create_dir_all(&partial).map_err(|e| e.to_string())?;
    let db_copy = partial.join(DB_FILE);
    conn.execute("VACUUM INTO ?1", [db_copy.to_string_lossy()])
        .map_err(sql)?;
    std::fs::File::open(&db_copy)
        .and_then(|f| f.sync_all())
        .map_err(|e| e.to_string())?;
    copy_tree(data_dir, &partial, true).map_err(|e| e.to_string())?;
    fsutil::sync_dir(&partial).map_err(|e| e.to_string())?;
    fsutil::durable_rename(&partial, &done).map_err(|e| e.to_string())?;
    Ok(done)
}

fn copy_tree(from: &Path, to: &Path, top: bool) -> std::io::Result<()> {
    for e in std::fs::read_dir(from)? {
        let e = e?;
        let name = e.file_name();
        if top && name.to_string_lossy().starts_with(DB_FILE) {
            continue; // the database and its -wal/-shm/-journal: VACUUM INTO covers it
        }
        let ty = e.file_type()?;
        let dest = to.join(&name);
        if ty.is_dir() {
            std::fs::create_dir_all(&dest)?;
            copy_tree(&e.path(), &dest, false)?;
            fsutil::sync_dir(&dest)?;
        } else if ty.is_file() {
            std::fs::copy(e.path(), &dest)?;
            std::fs::File::open(&dest)?.sync_all()?;
        }
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// Migrations
// ---------------------------------------------------------------------------

type MigrationFn = fn(&mut Connection, &Path, &DataKey) -> Result<(), String>;

/// Numbered migrations: `(from, to, run)`. Each commits `user_version = to`
/// with its schema change. M1c appends `(2, 3, …)`.
const MIGRATIONS: &[(i64, i64, MigrationFn)] = &[(0, 2, to_v2)];

fn run_migrations(
    conn: &mut Connection,
    data_dir: &Path,
    key: &DataKey,
    mut version: i64,
) -> Result<(), String> {
    while version < SCHEMA_VERSION {
        let (_, to, run) = MIGRATIONS
            .iter()
            .find(|(from, _, _)| *from == version)
            .ok_or_else(|| format!("no migration from schema {version}"))?;
        run(conn, data_dir, key)?;
        version = *to;
    }
    Ok(())
}

/// One v0.2.5 row.
struct LegacyRow {
    id: String,
    label: Option<String>,
    kind: String,
    category: Option<String>,
    confidential: bool,
    pinned: bool,
    body: Option<Vec<u8>>,
    created_at: Option<i64>,
    updated_at: Option<i64>,
    last_used_at: Option<i64>,
    use_count: Option<i64>,
    environment: Option<String>,
}

fn read_legacy_rows(conn: &Connection) -> Result<Vec<LegacyRow>, String> {
    if !table_exists(conn, "items")? {
        return Ok(Vec::new());
    }
    // Databases older than the Environments feature have no column; their
    // Items belong to Personal (what v0.2.5 itself backfilled).
    let env = if column_exists(conn, "items", "environment")? {
        "environment"
    } else {
        "'Personal'"
    };
    let mut stmt = conn
        .prepare(&format!(
            "SELECT id, label, kind, category, confidential, pinned, body, created_at, updated_at, \
             last_used_at, use_count, {env} FROM items"
        ))
        .map_err(sql)?;
    let rows = stmt
        .query_map([], |r| {
            Ok(LegacyRow {
                id: r.get(0)?,
                label: r.get(1)?,
                kind: r.get::<_, Option<String>>(2)?.unwrap_or_default(),
                category: r.get(3)?,
                confidential: r.get::<_, Option<i64>>(4)?.unwrap_or(0) != 0,
                pinned: r.get::<_, Option<i64>>(5)?.unwrap_or(0) != 0,
                body: r.get(6)?,
                created_at: r.get(7)?,
                updated_at: r.get(8)?,
                last_used_at: r.get(9)?,
                use_count: r.get(10)?,
                environment: r.get(11)?,
            })
        })
        .map_err(sql)?;
    rows.collect::<Result<_, _>>().map_err(sql)
}

/// A v2 row ready to insert.
struct NewRow {
    id: String,
    kind: &'static str,
    confidential: bool,
    pinned: bool,
    label: Vec<u8>,
    category: String,
    environment: String,
    body: Option<Vec<u8>>,
    file_meta: Option<Vec<u8>>,
    blob_name: Option<String>,
    content_type: Option<&'static str>,
    mime: Option<String>,
    size: i64,
    created_at: i64,
    updated_at: i64,
    last_used_at: i64,
    use_count: i64,
}

/// v0.2.5 stored seconds; format v2 stores milliseconds.
fn ms(secs: Option<i64>) -> i64 {
    secs.unwrap_or(0).saturating_mul(1000)
}

/// Migration 0 → 2: v0.2.5 (format v1) to format v2.
///
/// 1. Generate the key id. Decrypt every v1 body; write each file's v2 blob
///    under a new name (`<uuid>.qb2`, temp + fsync + rename) and the v2
///    Clipboard history as `clips.enc.v2`. The old `.bin` blobs and
///    `clips.enc` are not touched.
/// 2. In one transaction: rename the old table aside, create the v2 schema,
///    insert every re-encrypted row, write `meta` (key id + key check), drop
///    the old table, set `user_version = 2`, commit.
/// 3. After the commit: rename `clips.enc.v2` over `clips.enc`; the startup
///    sweep deletes the old `.bin` blobs, which no live row references.
///
/// Crash safety: before the commit the database is v0.2.5 and every old file
/// is intact (new files are unreferenced extras, swept after a later
/// successful migration). After the commit the database is v2 and every blob
/// it names exists (written and synced before the commit); a pending
/// `clips.enc.v2` is renamed into place on the next open, before anything can
/// write history. A failure (not a crash) also deletes the new files at once.
fn to_v2(conn: &mut Connection, data_dir: &Path, key: &DataKey) -> Result<(), String> {
    let key_id = KeyId::random();
    let blob_dir = data_dir.join(BLOB_DIR);
    let legacy = read_legacy_rows(conn)?;
    let mut written: Vec<PathBuf> = Vec::new();

    let res = (|| -> Result<(), String> {
        let mut rows = Vec::with_capacity(legacy.len());
        for r in &legacy {
            rows.push(convert_row(r, key, key_id, &blob_dir, &mut written)?);
        }

        let clips = data_dir.join(history::FILE);
        match std::fs::read(&clips) {
            Ok(ct) => {
                let pt = v1_decrypt(key, &ct).map_err(|e| format!("clipboard history: {e}"))?;
                let migrated = data_dir.join(history::MIGRATED);
                written.push(migrated.clone());
                fsutil::atomic_write(&migrated, &history::seal_clips(key, key_id, &pt)?)
                    .map_err(|e| format!("clipboard history: {e}"))?;
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => return Err(format!("clipboard history: {e}")),
        }
        failpoint::hit(failpoint::MIGRATE_AFTER_FILES).map_err(|e| e.to_string())?;

        let tx = conn.transaction().map_err(sql)?;
        if table_exists(&tx, "items")? {
            tx.execute_batch("ALTER TABLE items RENAME TO items_v025;")
                .map_err(sql)?;
        }
        tx.execute_batch(SCHEMA_V2).map_err(sql)?;
        {
            let mut ins = tx
                .prepare(
                    "INSERT INTO items (id, kind, confidential, pinned, label, category, environment, \
                     body, file_meta, blob_name, content_type, mime, size, created_at, updated_at, \
                     last_used_at, use_count) \
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17)",
                )
                .map_err(sql)?;
            for n in &rows {
                ins.execute(params![
                    n.id,
                    n.kind,
                    n.confidential as i64,
                    n.pinned as i64,
                    n.label,
                    n.category,
                    n.environment,
                    n.body,
                    n.file_meta,
                    n.blob_name,
                    n.content_type,
                    n.mime,
                    n.size,
                    n.created_at,
                    n.updated_at,
                    n.last_used_at,
                    n.use_count
                ])
                .map_err(sql)?;
            }
        }
        let check = seal(key, key_id, &key_check_binding(), KEY_CHECK_PLAINTEXT)?;
        tx.execute(
            "INSERT INTO meta (id, key_id, key_check, created_at) VALUES (1, ?1, ?2, ?3)",
            params![key_id.0.to_vec(), check, now_ms()],
        )
        .map_err(sql)?;
        tx.execute_batch("DROP TABLE IF EXISTS items_v025; PRAGMA user_version = 2;")
            .map_err(sql)?;
        failpoint::hit(failpoint::MIGRATE_BEFORE_COMMIT).map_err(|e| e.to_string())?;
        tx.commit().map_err(sql)
    })();

    if let Err(e) = res {
        if !failpoint::is_crash_msg(&e) {
            for p in &written {
                let _ = std::fs::remove_file(p);
            }
        }
        return Err(e);
    }
    failpoint::hit(failpoint::MIGRATE_AFTER_COMMIT).map_err(|e| e.to_string())?;
    finish_pending(data_dir)
}

fn convert_row(
    r: &LegacyRow,
    key: &DataKey,
    key_id: KeyId,
    blob_dir: &Path,
    written: &mut Vec<PathBuf>,
) -> Result<NewRow, String> {
    let id = r.id.as_str();
    let is_file = r.kind == "File";
    let kind = if is_file {
        AadKind::File
    } else {
        AadKind::Text
    };
    let b = |f| Binding::item(id, f, r.confidential, kind);
    let body = r
        .body
        .as_deref()
        .ok_or_else(|| format!("item {id}: no body"))?;
    let body = v1_decrypt(key, body).map_err(|e| format!("item {id}: {e}"))?;
    let label = r.label.clone().unwrap_or_default();
    let mut row = NewRow {
        id: r.id.clone(),
        kind: if is_file { "File" } else { "Text" },
        confidential: r.confidential,
        pinned: r.pinned,
        label: seal(key, key_id, &b(field::LABEL), label.as_bytes())?,
        category: r.category.clone().unwrap_or_else(|| "Uncategorized".into()),
        environment: r.environment.clone().unwrap_or_else(|| "Personal".into()),
        body: None,
        file_meta: None,
        blob_name: None,
        content_type: None,
        mime: None,
        size: 0,
        created_at: ms(r.created_at),
        updated_at: ms(r.updated_at),
        last_used_at: ms(r.last_used_at),
        use_count: r.use_count.unwrap_or(0),
    };
    if !is_file {
        row.size = body.len() as i64;
        row.body = Some(seal(key, key_id, &b(field::BODY), &body)?);
        return Ok(row);
    }

    // v0.2.5 file body: JSON {filename, mime, size}; bytes in blobs/<id>.bin.
    let meta: serde_json::Value =
        serde_json::from_slice(&body).map_err(|e| format!("item {id}: bad file metadata: {e}"))?;
    let meta = FileMeta {
        filename: meta["filename"].as_str().unwrap_or("file").to_string(),
        mime: meta["mime"]
            .as_str()
            .unwrap_or("application/octet-stream")
            .to_string(),
    };
    let old = std::fs::read(blob_dir.join(format!("{id}.bin")))
        .map_err(|e| format!("item {id}: file blob: {e}"))?;
    let bytes = v1_decrypt(key, &old).map_err(|e| format!("item {id}: file blob: {e}"))?;
    let name = blobs::new_name();
    written.push(blob_dir.join(&name));
    let size = blobs::write(
        blob_dir,
        &name,
        key,
        key_id,
        &b(field::FILE),
        &mut Cursor::new(bytes),
    )?;
    row.size = size as i64;
    row.blob_name = Some(name);
    row.file_meta = Some(seal(
        key,
        key_id,
        &b(field::FILE_META),
        &serde_json::to_vec(&meta).map_err(|e| e.to_string())?,
    )?);
    if !r.confidential {
        row.content_type = Some(file_content_type(&meta.mime));
        row.mime = Some(meta.mime);
    }
    Ok(row)
}

/// Delete every file in the blobs folder that no live Item references:
/// blobs of deleted Items whose removal was interrupted, blobs written for an
/// Item whose insert failed, v1 `.bin` blobs after the migration, and temp
/// files of interrupted writes. Returns the count removed.
pub(crate) fn sweep_blobs(blob_dir: &Path, live: &HashSet<String>) -> u32 {
    let Ok(entries) = std::fs::read_dir(blob_dir) else {
        return 0;
    };
    let mut n = 0;
    for e in entries.flatten() {
        let name = e.file_name().to_string_lossy().to_string();
        let is_file = e.file_type().map(|t| t.is_file()).unwrap_or(false);
        if is_file && !live.contains(&name) && std::fs::remove_file(e.path()).is_ok() {
            n += 1;
        }
    }
    n
}

/// Delete temp files an interrupted Clipboard history save left behind.
pub(crate) fn sweep_history_temps(data_dir: &Path) -> u32 {
    let prefix = fsutil::temp_prefix(history::FILE);
    let Ok(entries) = std::fs::read_dir(data_dir) else {
        return 0;
    };
    let mut n = 0;
    for e in entries.flatten() {
        if e.file_name().to_string_lossy().starts_with(&prefix)
            && std::fs::remove_file(e.path()).is_ok()
        {
            n += 1;
        }
    }
    n
}

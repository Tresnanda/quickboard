//! Opening the database: the data probe, the key check, the snapshot and the
//! numbered schema migrations (ADR 0005).
//!
//! The schema version is SQLite's `PRAGMA user_version`:
//!
//! - `0`: v0.2.5 (format v1), or an empty database.
//! - `2`: format v2 ([`SCHEMA_V2`]): encrypted Items, plaintext Category and
//!   Environment names, history in `clips.enc`, Tray and settings still in
//!   the webviews' localStorage.
//! - `3`: format v3 ([`SCHEMA_V3`]): Environments, Categories, appearance,
//!   clips, Tray and settings as encrypted tables; see [`to_v3`].
//! - `4`: v3 plus the recovery key columns in `meta` and the `snapshots`
//!   record ([`SCHEMA_V4`]).
//! - `5`: v4 plus the `cover_cache` table of generated covers
//!   ([`SCHEMA_V5`]); every Category's appearance names its cover style
//!   (Silk); see [`to_v5`].
//!
//! Before any pending migration runs on a folder that holds data, the whole
//! folder is copied into a sibling `<folder>.backup-v<from>-<ms>` folder.
//! Each migration commits its schema change and `user_version` in one
//! transaction. File work that can't be in the transaction (re-encrypting
//! blobs and `clips.enc`) is written beside the old files under new names
//! first; the commit is what switches over. Plaintext files a migration
//! imports (history, staged Tray files, clip captures) are deleted only after
//! its commit, and again on every later open. See [`to_v2`] and [`to_v3`] for
//! the crash-safety argument.
//!
//! A row, blob or history file a migration can't decrypt doesn't abort it: it
//! is set aside in `quarantine/` ([`crate::quarantine`]) and the rest
//! migrates. Only a failure of the migration itself (I/O, SQL) aborts, and
//! then nothing has changed.
//!
//! Snapshot retention: a successful migration records its snapshot in
//! `snapshots`; at the first open [`SNAPSHOT_KEEP_MS`] or more after that, the
//! snapshot folder is deleted. Snapshots of failed migrations are never
//! recorded, so never deleted automatically.

use std::collections::HashSet;
use std::io::Cursor;
use std::path::{Path, PathBuf};

use rusqlite::{params, Connection, OptionalExtension};

use crate::blobs;
use crate::crypto::{field, open, seal, v1_decrypt, AadKind, Binding, DataKey, KeyId};
use crate::failpoint;
use crate::fsutil::{self, now_ms};
use crate::history;
use crate::legacy;
use crate::quarantine::{self, raw_value, Quarantine};
use crate::seal::Sealer;
use crate::store::{file_content_type, FileMeta};
use crate::Paths;

pub(crate) const DB_FILE: &str = "quickboard.db";
pub(crate) const BLOB_DIR: &str = "blobs";
/// The schema this build reads and writes.
pub(crate) const SCHEMA_VERSION: i64 = 5;
/// How long the snapshot of a successful migration is kept (14 days).
pub(crate) const SNAPSHOT_KEEP_MS: i64 = 14 * 24 * 60 * 60 * 1000;
/// Where v0.2.5–v2 staged Tray files lived (plaintext), under the data dir.
pub(crate) const LEGACY_STAGED_DIR: &str = "staged";
/// Where v0.2.5–v2 parked clipboard image captures (plaintext), under temp.
pub(crate) const LEGACY_CLIP_DIR: &str = "quickboard-clip";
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

/// What format v3 adds to v2. `items` is rebuilt with `environment_id` and
/// `category_id` instead of the plaintext names (see [`to_v3`]). Every name,
/// label, value and setting is a ciphertext bound to its row; plaintext is
/// ids, timestamps, flags, sizes, kinds and order.
pub(crate) const SCHEMA_V3: &str = "
CREATE TABLE environments(
  id TEXT PRIMARY KEY NOT NULL,
  name BLOB NOT NULL,
  position INTEGER NOT NULL,
  created_at INTEGER NOT NULL,
  updated_at INTEGER NOT NULL
);
CREATE TABLE categories(
  id TEXT PRIMARY KEY NOT NULL,
  environment_id TEXT NOT NULL REFERENCES environments(id),
  name BLOB NOT NULL,
  created_at INTEGER NOT NULL,
  updated_at INTEGER NOT NULL
);
CREATE INDEX categories_env ON categories(environment_id);
CREATE TABLE items_v3(
  id TEXT PRIMARY KEY NOT NULL,
  kind TEXT NOT NULL CHECK (kind IN ('Text', 'File')),
  confidential INTEGER NOT NULL DEFAULT 0,
  pinned INTEGER NOT NULL DEFAULT 0,
  label BLOB,
  environment_id TEXT REFERENCES environments(id),
  category_id TEXT REFERENCES categories(id),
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
CREATE TABLE appearance(
  owner_kind TEXT NOT NULL CHECK (owner_kind IN ('item', 'category', 'environment')),
  owner_id TEXT NOT NULL,
  data BLOB NOT NULL,
  cover_blob TEXT,
  updated_at INTEGER NOT NULL,
  PRIMARY KEY (owner_kind, owner_id)
);
CREATE TABLE clips(
  id TEXT PRIMARY KEY NOT NULL,
  kind TEXT NOT NULL CHECK (kind IN ('text', 'image')),
  seq INTEGER NOT NULL,
  captured_at INTEGER NOT NULL,
  bytes INTEGER NOT NULL,
  data BLOB NOT NULL,
  blob_name TEXT,
  thumb_blob TEXT,
  removed_at INTEGER
);
CREATE TABLE tray_lanes(
  id TEXT PRIMARY KEY NOT NULL,
  name BLOB NOT NULL,
  position INTEGER NOT NULL
);
CREATE TABLE kv(
  key TEXT PRIMARY KEY NOT NULL,
  value BLOB NOT NULL,
  updated_at INTEGER NOT NULL
);
CREATE TABLE legacy_files(
  id TEXT PRIMARY KEY NOT NULL,
  data BLOB NOT NULL,
  blob_name TEXT NOT NULL
);
ALTER TABLE meta ADD COLUMN legacy_import_at INTEGER;
";

/// Created after `items` is rebuilt, because it references it.
const SCHEMA_V3_TRAY: &str = "
CREATE INDEX items_live ON items(deleted_at);
CREATE TABLE tray_entries(
  id TEXT PRIMARY KEY NOT NULL,
  kind TEXT NOT NULL CHECK (kind IN ('item', 'text', 'file')),
  item_id TEXT REFERENCES items(id),
  lane_id TEXT REFERENCES tray_lanes(id),
  position INTEGER NOT NULL,
  transient INTEGER NOT NULL DEFAULT 0,
  data BLOB NOT NULL,
  blob_name TEXT,
  size INTEGER,
  created_at INTEGER NOT NULL,
  removed_at INTEGER
);
";

/// What format v4 adds to v3: the recovery key in `meta` (see
/// [`crate::recovery`]) and the record of snapshots taken before successful
/// migrations, which retention deletes after [`SNAPSHOT_KEEP_MS`].
pub(crate) const SCHEMA_V4: &str = "
ALTER TABLE meta ADD COLUMN recovery_salt BLOB;
ALTER TABLE meta ADD COLUMN recovery_params TEXT;
ALTER TABLE meta ADD COLUMN recovery_wrapped BLOB;
ALTER TABLE meta ADD COLUMN recovery_created_at INTEGER;
ALTER TABLE meta ADD COLUMN recovery_saved_at INTEGER;
CREATE TABLE snapshots(
  name TEXT PRIMARY KEY NOT NULL,
  from_version INTEGER NOT NULL,
  to_version INTEGER NOT NULL,
  migrated_at INTEGER NOT NULL
);
";

/// What format v5 adds to v4: the cache of generated covers (see
/// [`crate::cover_cache`]). `params` is the sealed render key; the PNG is a
/// blob. Plaintext: owner kind and id, pixel size, a timestamp.
pub(crate) const SCHEMA_V5: &str = "
CREATE TABLE cover_cache(
  owner_kind TEXT NOT NULL CHECK (owner_kind IN ('item', 'category', 'environment', 'avatar')),
  owner_id TEXT NOT NULL,
  width INTEGER NOT NULL,
  height INTEGER NOT NULL,
  params BLOB NOT NULL,
  blob_name TEXT NOT NULL,
  created_at INTEGER NOT NULL,
  PRIMARY KEY (owner_kind, owner_id, width, height)
);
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

pub(crate) fn column_exists(conn: &Connection, table: &str, col: &str) -> Result<bool, String> {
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

/// A `file:` URI for `path`, escaping what SQLite's URI parser treats
/// specially.
fn sqlite_uri(path: &Path, query: &str) -> String {
    let mut out = String::from("file:");
    for c in path.to_string_lossy().chars() {
        match c {
            '%' => out.push_str("%25"),
            '?' => out.push_str("%3f"),
            '#' => out.push_str("%23"),
            ' ' => out.push_str("%20"),
            c => out.push(c),
        }
    }
    out.push('?');
    out.push_str(query);
    out
}

/// Whether `data_dir` already holds Quickboard data, decided without creating
/// or writing anything, the database's `-wal`/`-shm` files included: a
/// non-empty `-wal` (committed pages not yet checkpointed), a `meta` row, any
/// legacy Item row, any blob, or a Clipboard history file. The database is
/// read with `immutable=1`, so SQLite takes no locks and never opens,
/// checkpoints or deletes the WAL. The key provider can't tell a first run
/// from a lost key; this can.
pub(crate) fn has_data(data_dir: &Path) -> Result<bool, String> {
    let db = data_dir.join(DB_FILE);
    if db.exists() {
        let wal = data_dir.join(format!("{DB_FILE}-wal"));
        if std::fs::metadata(&wal)
            .map(|m| m.len() > 0)
            .unwrap_or(false)
        {
            return Ok(true);
        }
        let conn = Connection::open_with_flags(
            sqlite_uri(&db, "immutable=1"),
            rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY | rusqlite::OpenFlags::SQLITE_OPEN_URI,
        )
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
/// [`SCHEMA_VERSION`], and finish any file work a crash interrupted. Returns
/// the connection (WAL mode, foreign keys on) and the key id.
pub(crate) fn open_db(
    paths: &Paths,
    key: &DataKey,
    had_data: bool,
    now: i64,
) -> Result<(Connection, KeyId), DbError> {
    let data_dir = &paths.data_dir;
    let mut conn = Connection::open(data_dir.join(DB_FILE)).map_err(|e| DbError::Store(sql(e)))?;
    // Zero the content of deleted rows and dropped tables, so a tombstone or
    // a migrated-away table leaves no old plaintext in free pages.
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
    quarantine::settle(data_dir, from);

    if from < SCHEMA_VERSION {
        if from < 2 {
            // A crashed earlier 0→2 attempt may have left a converted clips
            // file; the old state is current, so it is stale.
            let _ = std::fs::remove_file(data_dir.join(history::MIGRATED));
        } else {
            // A committed 0→2 may still have its converted clips file pending.
            finish_v2(data_dir).map_err(DbError::Store)?;
        }
        let backup = if had_data {
            Some(
                snapshot(&conn, paths, from).map_err(|message| DbError::Migration {
                    from,
                    to: SCHEMA_VERSION,
                    message: format!("could not snapshot the data folder: {message}"),
                    backup: None,
                })?,
            )
        } else {
            None
        };
        run_migrations(&mut conn, paths, key, from, now).map_err(|message| DbError::Migration {
            from,
            to: SCHEMA_VERSION,
            message,
            backup: backup.clone(),
        })?;
        // Every migration committed. Record the snapshot for retention; a
        // failure only means it is kept (the safe direction).
        if let Some(b) = &backup {
            let _ = record_snapshot(&conn, b, from, now);
        }
        // Rebuild the file without the old pages. Not needed for correctness,
        // so a failure here is not a migration failure.
        let _ = conn.execute_batch("VACUUM;");
    }

    finish_v3(paths);
    quarantine::settle(data_dir, SCHEMA_VERSION);
    expire_snapshots(&conn, paths, now);
    conn.pragma_update(None, "journal_mode", "WAL")
        .map_err(|e| DbError::Store(sql(e)))?;
    conn.pragma_update(None, "synchronous", "FULL")
        .map_err(|e| DbError::Store(sql(e)))?;
    conn.pragma_update(None, "foreign_keys", "ON")
        .map_err(|e| DbError::Store(sql(e)))?;
    let (key_id, _) = read_meta(&conn).map_err(DbError::Store)?;
    Ok((conn, key_id))
}

pub(crate) fn read_meta(conn: &Connection) -> Result<(KeyId, Vec<u8>), String> {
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

pub(crate) fn verify_key_check(key: &DataKey, key_id: KeyId, check: &[u8]) -> bool {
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

/// Finish what a crash after the 0→2 commit left undone: put the converted
/// Clipboard history in place. Only called once the database is v2.
fn finish_v2(data_dir: &Path) -> Result<(), String> {
    let migrated = data_dir.join(history::MIGRATED);
    if migrated.exists() {
        fsutil::durable_rename(&migrated, &data_dir.join(history::FILE))
            .map_err(|e| format!("could not finish the clipboard history upgrade: {e}"))?;
    }
    Ok(())
}

/// Delete the plaintext files the 2→3 migration imported: the history file,
/// the staged Tray files and the clip captures. Runs on every open at v3, so
/// a crash between the commit and the delete is finished on the next open.
/// Best-effort: what can't be deleted now is tried again next time.
fn finish_v3(paths: &Paths) {
    let d = &paths.data_dir;
    let _ = std::fs::remove_file(d.join(history::FILE));
    let _ = std::fs::remove_file(d.join(history::MIGRATED));
    let _ = std::fs::remove_dir_all(d.join(LEGACY_STAGED_DIR));
    let _ = std::fs::remove_dir_all(paths.temp_dir.join(LEGACY_CLIP_DIR));
    sweep_history_temps(d);
}

// ---------------------------------------------------------------------------
// Snapshot
// ---------------------------------------------------------------------------

/// Copy the whole data folder into `<parent>/<name>.backup-v<from>-<ms>`,
/// plus (before v3) the temp folder of clipboard image captures as
/// `quickboard-clip/` inside it, since the 2→3 migration deletes it.
/// The database is copied with `VACUUM INTO` (consistent whatever the journal
/// mode); every other file is copied and synced. The copy is built under a
/// `.partial` name and renamed when complete, so a crash never leaves a
/// half-written folder that looks like a backup.
fn snapshot(conn: &Connection, paths: &Paths, from: i64) -> Result<PathBuf, String> {
    let data_dir = &paths.data_dir;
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
    let clips = paths.temp_dir.join(LEGACY_CLIP_DIR);
    if from < 3 && clips.is_dir() {
        let dest = partial.join(LEGACY_CLIP_DIR);
        std::fs::create_dir_all(&dest).map_err(|e| e.to_string())?;
        copy_tree(&clips, &dest, false).map_err(|e| e.to_string())?;
        fsutil::sync_dir(&dest).map_err(|e| e.to_string())?;
    }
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

/// Whether `name` is a snapshot folder name of the data folder `data_name`:
/// `<data_name>.backup-v<digits>-<digits>`. Guards the delete against a
/// tampered `snapshots` row naming any other path.
fn is_snapshot_name(data_name: &str, name: &str) -> bool {
    let Some(rest) = name.strip_prefix(&format!("{data_name}.backup-v")) else {
        return false;
    };
    let mut parts = rest.split('-');
    let ok =
        |p: Option<&str>| p.is_some_and(|p| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit()));
    ok(parts.next()) && ok(parts.next()) && parts.next().is_none()
}

fn record_snapshot(conn: &Connection, snapshot: &Path, from: i64, now: i64) -> Result<(), String> {
    let name = snapshot
        .file_name()
        .ok_or("the snapshot has no name")?
        .to_string_lossy()
        .to_string();
    conn.execute(
        "INSERT OR REPLACE INTO snapshots (name, from_version, to_version, migrated_at) \
         VALUES (?1, ?2, ?3, ?4)",
        params![name, from, SCHEMA_VERSION, now],
    )
    .map_err(sql)?;
    Ok(())
}

/// Delete the snapshots of successful migrations that are
/// [`SNAPSHOT_KEEP_MS`] or more old. Best-effort: what can't be deleted now is
/// tried again at the next open.
fn expire_snapshots(conn: &Connection, paths: &Paths, now: i64) {
    let (Some(parent), Some(data_name)) = (paths.data_dir.parent(), paths.data_dir.file_name())
    else {
        return;
    };
    let data_name = data_name.to_string_lossy().to_string();
    let due: Vec<String> = match conn
        .prepare("SELECT name FROM snapshots WHERE migrated_at <= ?1")
        .and_then(|mut st| {
            st.query_map([now - SNAPSHOT_KEEP_MS], |r| r.get::<_, String>(0))?
                .collect::<Result<_, _>>()
        }) {
        Ok(v) => v,
        Err(_) => return,
    };
    for name in due {
        if !is_snapshot_name(&data_name, &name) {
            let _ = conn.execute("DELETE FROM snapshots WHERE name=?1", [&name]);
            continue;
        }
        let dir = parent.join(&name);
        let gone = match std::fs::remove_dir_all(&dir) {
            Ok(()) => true,
            Err(e) => e.kind() == std::io::ErrorKind::NotFound,
        };
        if gone {
            let _ = conn.execute("DELETE FROM snapshots WHERE name=?1", [&name]);
        }
    }
}

// ---------------------------------------------------------------------------
// Migrations
// ---------------------------------------------------------------------------

type MigrationFn = fn(&mut Connection, &Paths, &DataKey, &mut Quarantine) -> Result<(), String>;

/// Numbered migrations: `(from, to, run)`. Each commits `user_version = to`
/// with its schema change, and seals its quarantine manifest before that
/// commit.
const MIGRATIONS: &[(i64, i64, MigrationFn)] =
    &[(0, 2, to_v2), (2, 3, to_v3), (3, 4, to_v4), (4, 5, to_v5)];

fn run_migrations(
    conn: &mut Connection,
    paths: &Paths,
    key: &DataKey,
    version: i64,
    now: i64,
) -> Result<(), String> {
    run_migrations_to(conn, paths, key, version, SCHEMA_VERSION, now)
}

fn run_migrations_to(
    conn: &mut Connection,
    paths: &Paths,
    key: &DataKey,
    mut version: i64,
    target: i64,
    now: i64,
) -> Result<(), String> {
    while version < target {
        let (_, to, run) = MIGRATIONS
            .iter()
            .find(|(from, _, _)| *from == version)
            .ok_or_else(|| format!("no migration from schema {version}"))?;
        let mut q = Quarantine::new(&paths.data_dir, version, *to, now);
        let res = run(conn, paths, key, &mut q);
        // The commit, not the result, decides whether the quarantine stays: a
        // step can fail after its commit (finishing file work).
        let committed = user_version(conn).map(|v| v >= *to).unwrap_or(false);
        match &res {
            Err(e) if failpoint::is_crash_msg(e) => {} // left for `settle`
            _ if committed => q.promote()?,
            _ => q.discard(),
        }
        res?;
        version = *to;
    }
    Ok(())
}

/// Bring the database in `paths` to schema `target` only (below
/// [`SCHEMA_VERSION`]), as an older build would leave it: for tests of a
/// later migration. No snapshot, no key check.
#[cfg(test)]
pub(crate) fn migrate_to(paths: &Paths, key: &DataKey, target: i64) -> Result<(), String> {
    let mut conn = Connection::open(paths.data_dir.join(DB_FILE)).map_err(sql)?;
    let from = user_version(&conn)?;
    run_migrations_to(&mut conn, paths, key, from, target, now_ms())?;
    finish_v3(paths);
    Ok(())
}

/// Migration 3 → 4: the recovery key columns and the snapshot record. Pure
/// schema; one transaction.
fn to_v4(conn: &mut Connection, _: &Paths, _: &DataKey, _: &mut Quarantine) -> Result<(), String> {
    let tx = conn.transaction().map_err(sql)?;
    tx.execute_batch(SCHEMA_V4).map_err(sql)?;
    tx.execute_batch("PRAGMA user_version = 4;").map_err(sql)?;
    tx.commit().map_err(sql)
}

/// Migration 4 → 5: the `cover_cache` table, and every existing Category
/// keeps its tint and becomes Silk (its style written into its sealed
/// appearance). One transaction; no file work. A Category whose appearance
/// row doesn't open keeps that row as it was (and draws as Silk, the
/// default): it was already unreadable, so there is nothing to quarantine
/// that would help.
fn to_v5(
    conn: &mut Connection,
    paths: &Paths,
    key: &DataKey,
    _: &mut Quarantine,
) -> Result<(), String> {
    let (key_id, _) = read_meta(conn)?;
    let s = Sealer::new(key.duplicate(), key_id, paths.data_dir.join(BLOB_DIR));
    let tx = conn.transaction().map_err(sql)?;
    tx.execute_batch(SCHEMA_V5).map_err(sql)?;
    crate::appearance::default_categories_to_silk(&s, &tx)?;
    tx.execute_batch("PRAGMA user_version = 5;").map_err(sql)?;
    failpoint::hit(failpoint::MIGRATE5_BEFORE_COMMIT).map_err(|e| e.to_string())?;
    tx.commit().map_err(sql)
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
///
/// A row whose body, metadata or blob doesn't decrypt (or whose blob is
/// missing), and a history file that doesn't decrypt, are quarantined and
/// left out; the old files stay until the sweep, as for every other row.
fn to_v2(
    conn: &mut Connection,
    paths: &Paths,
    key: &DataKey,
    q: &mut Quarantine,
) -> Result<(), String> {
    let data_dir = &paths.data_dir;
    let key_id = KeyId::random();
    let blob_dir = data_dir.join(BLOB_DIR);
    let legacy = read_legacy_rows(conn)?;
    let mut written: Vec<PathBuf> = Vec::new();
    let mut history_quarantined = false;

    let res = (|| -> Result<(), String> {
        let mut rows = Vec::with_capacity(legacy.len());
        for r in &legacy {
            match convert_row(r, key, key_id, &blob_dir, &mut written) {
                Ok(row) => rows.push(row),
                Err(RowError::Fatal(e)) => return Err(e),
                Err(RowError::Unreadable(reason)) => {
                    let raw = raw_row(conn, &r.id)?;
                    let blob = (r.kind == "File").then(|| blob_dir.join(format!("{}.bin", r.id)));
                    q.add_item(key, key_id, &r.id, &reason, &raw, blob.as_deref())?;
                }
            }
        }

        let clips = data_dir.join(history::FILE);
        match std::fs::read(&clips) {
            Ok(ct) => match v1_decrypt(key, &ct) {
                Ok(pt) => {
                    let pt = zeroize::Zeroizing::new(pt);
                    let migrated = data_dir.join(history::MIGRATED);
                    written.push(migrated.clone());
                    fsutil::atomic_write(&migrated, &history::seal_clips(key, key_id, &pt)?)
                        .map_err(|e| format!("clipboard history: {e}"))?;
                }
                Err(e) => {
                    q.add_history(&ct, &format!("clipboard history: {e}"))?;
                    history_quarantined = true;
                }
            },
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => return Err(format!("clipboard history: {e}")),
        }
        failpoint::hit(failpoint::MIGRATE_AFTER_FILES).map_err(|e| e.to_string())?;
        q.seal_manifest()?;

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
    if history_quarantined {
        // Its copy is in quarantine (and the snapshot); a v1 file left here
        // would be quarantined again by the next migration.
        let _ = std::fs::remove_file(data_dir.join(history::FILE));
    }
    failpoint::hit(failpoint::MIGRATE_AFTER_COMMIT).map_err(|e| e.to_string())?;
    finish_v2(data_dir)
}

/// Why a v0.2.5 row didn't convert.
enum RowError {
    /// Its data can't be read (fails to decrypt, is malformed, or its blob
    /// is gone): quarantine it and go on.
    Unreadable(String),
    /// The migration itself failed (I/O, encryption): abort.
    Fatal(String),
}

/// Every column of one v0.2.5 row, raw, for the quarantine.
fn raw_row(conn: &Connection, id: &str) -> Result<serde_json::Value, String> {
    let mut stmt = conn
        .prepare("SELECT * FROM items WHERE id=?1")
        .map_err(sql)?;
    let names: Vec<String> = stmt.column_names().iter().map(|s| s.to_string()).collect();
    stmt.query_row([id], |r| {
        let mut m = serde_json::Map::new();
        for (i, n) in names.iter().enumerate() {
            m.insert(n.clone(), raw_value(r.get_ref(i)?));
        }
        Ok(serde_json::Value::Object(m))
    })
    .map_err(sql)
}

fn convert_row(
    r: &LegacyRow,
    key: &DataKey,
    key_id: KeyId,
    blob_dir: &Path,
    written: &mut Vec<PathBuf>,
) -> Result<NewRow, RowError> {
    use RowError::{Fatal, Unreadable};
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
        .ok_or_else(|| Unreadable(format!("item {id}: no body")))?;
    let body = zeroize::Zeroizing::new(
        v1_decrypt(key, body).map_err(|e| Unreadable(format!("item {id}: {e}")))?,
    );
    let label = r.label.clone().unwrap_or_default();
    let mut row = NewRow {
        id: r.id.clone(),
        kind: if is_file { "File" } else { "Text" },
        confidential: r.confidential,
        pinned: r.pinned,
        label: seal(key, key_id, &b(field::LABEL), label.as_bytes()).map_err(Fatal)?,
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
        row.body = Some(seal(key, key_id, &b(field::BODY), &body).map_err(Fatal)?);
        return Ok(row);
    }

    // v0.2.5 file body: JSON {filename, mime, size}; bytes in blobs/<id>.bin.
    let meta: serde_json::Value = serde_json::from_slice(&body)
        .map_err(|e| Unreadable(format!("item {id}: bad file metadata: {e}")))?;
    let meta = FileMeta {
        filename: meta["filename"].as_str().unwrap_or("file").to_string(),
        mime: meta["mime"]
            .as_str()
            .unwrap_or("application/octet-stream")
            .to_string(),
    };
    let old = std::fs::read(blob_dir.join(format!("{id}.bin"))).map_err(|e| {
        let msg = format!("item {id}: file blob: {e}");
        if e.kind() == std::io::ErrorKind::NotFound {
            Unreadable(msg)
        } else {
            Fatal(msg)
        }
    })?;
    let bytes = zeroize::Zeroizing::new(
        v1_decrypt(key, &old).map_err(|e| Unreadable(format!("item {id}: file blob: {e}")))?,
    );
    let name = blobs::new_name();
    written.push(blob_dir.join(&name));
    let size = blobs::write(
        blob_dir,
        &name,
        key,
        key_id,
        &b(field::FILE),
        &mut Cursor::new(bytes.as_slice()),
    )
    .map_err(Fatal)?;
    row.size = size as i64;
    row.blob_name = Some(name);
    row.file_meta = Some(
        seal(
            key,
            key_id,
            &b(field::FILE_META),
            &serde_json::to_vec(&meta).map_err(|e| Fatal(e.to_string()))?,
        )
        .map_err(Fatal)?,
    );
    if !r.confidential {
        row.content_type = Some(file_content_type(&meta.mime));
        row.mime = Some(meta.mime);
    }
    Ok(row)
}

/// Migration 2 → 3: format v2 to format v3.
///
/// 1. Read every Item's plaintext Category and Environment name and give
///    each distinct Environment (by name) and Category (by Environment and
///    name) an id. Decrypt `clips.enc`; write each image clip's PNG (read from
///    its `quickboard-clip` path, if still there) and thumbnail as encrypted
///    blobs. Write every file under `<data>/staged/` and
///    `<temp>/quickboard-clip/` as an encrypted blob too (`legacy_files`):
///    the webview's localStorage still names them by path, and the one-time
///    legacy import ([`crate::Core::import_legacy`]) moves them to the Tray.
/// 2. In one transaction: create the v3 tables, insert the Environments and
///    Categories with sealed names, rebuild `items` with their ids (no
///    plaintext names), insert the clips and legacy files, set
///    `user_version = 3`, commit.
/// 3. After the commit: delete `clips.enc`, `staged/` and `quickboard-clip/`
///    (also done on every later open, see [`finish_v3`]).
///
/// Crash safety: before the commit the database is v2 and every plaintext
/// file is intact; blobs written so far are unreferenced and swept after a
/// later successful open. After the commit every blob the rows name exists.
/// A `clips.enc` that fails to decrypt is quarantined, not imported.
fn to_v3(
    conn: &mut Connection,
    paths: &Paths,
    key: &DataKey,
    q: &mut Quarantine,
) -> Result<(), String> {
    let data_dir = &paths.data_dir;
    let (key_id, _) = read_meta(conn)?;
    let s = Sealer::new(key.duplicate(), key_id, data_dir.join(BLOB_DIR));
    let mut written: Vec<String> = Vec::new();

    let res = (|| -> Result<(), String> {
        // Environments and Categories by name, in name order.
        // (id, category, environment, deleted_at)
        type ItemRow = (String, Option<String>, Option<String>, Option<i64>);
        let rows: Vec<ItemRow> = {
            let mut stmt = conn
                .prepare("SELECT id, category, environment, deleted_at FROM items ORDER BY rowid")
                .map_err(sql)?;
            let rows = stmt
                .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)))
                .map_err(sql)?;
            rows.collect::<Result<_, _>>().map_err(sql)?
        };
        let mut envs: std::collections::BTreeMap<String, String> = Default::default();
        let mut cats: std::collections::BTreeMap<(String, String), String> = Default::default();
        let mut placement: Vec<(String, String, String)> = Vec::new();
        for (id, cat, env, deleted) in &rows {
            if deleted.is_some() {
                continue;
            }
            let env = env
                .clone()
                .filter(|e| !e.trim().is_empty())
                .unwrap_or_else(|| "Personal".into());
            let cat = cat
                .clone()
                .filter(|c| !c.trim().is_empty())
                .unwrap_or_else(|| crate::taxonomy::UNCATEGORIZED.into());
            let env_id = envs
                .entry(env.clone())
                .or_insert_with(|| uuid::Uuid::new_v4().to_string())
                .clone();
            let cat_id = cats
                .entry((env, cat))
                .or_insert_with(|| uuid::Uuid::new_v4().to_string())
                .clone();
            placement.push((id.clone(), env_id, cat_id));
        }

        // Clipboard history and legacy plaintext files, as blobs.
        let mut clips = Vec::new();
        match history::load_v2(data_dir, key, key_id)? {
            history::Loaded::None => {}
            history::Loaded::Json(json) => {
                for c in legacy::parse_clips(&json) {
                    clips.push(legacy::prepare_clip(&s, &c, None, &mut written)?);
                }
            }
            history::Loaded::Unreadable { raw, reason } => q.add_history(&raw, &reason)?,
        }
        let mut files = Vec::new();
        for f in legacy::collect_files(&[
            data_dir.join(LEGACY_STAGED_DIR),
            paths.temp_dir.join(LEGACY_CLIP_DIR),
        ]) {
            let lf = legacy::prepare_file(&s, &f)?;
            written.push(lf.blob_name.clone());
            files.push(lf);
        }
        failpoint::hit(failpoint::MIGRATE3_AFTER_FILES).map_err(|e| e.to_string())?;
        q.seal_manifest()?;

        let tx = conn.transaction().map_err(sql)?;
        tx.execute_batch(SCHEMA_V3).map_err(sql)?;
        let now = now_ms();
        for (pos, (name, id)) in envs.iter().enumerate() {
            crate::taxonomy::insert_env(&s, &tx, id, name, pos as i64, now)?;
        }
        for ((env, name), id) in &cats {
            crate::taxonomy::insert_category(&s, &tx, id, &envs[env], name, now)?;
        }
        tx.execute_batch(
            "CREATE TEMP TABLE _placement(item_id TEXT PRIMARY KEY, env_id TEXT, cat_id TEXT);",
        )
        .map_err(sql)?;
        {
            let mut ins = tx
                .prepare("INSERT INTO _placement VALUES (?1, ?2, ?3)")
                .map_err(sql)?;
            for (id, env_id, cat_id) in &placement {
                ins.execute(params![id, env_id, cat_id]).map_err(sql)?;
            }
        }
        tx.execute_batch(
            "INSERT INTO items_v3 (id, kind, confidential, pinned, label, environment_id,                category_id, body, file_meta, blob_name, content_type, mime, size, created_at,                updated_at, last_used_at, use_count, deleted_at)              SELECT i.id, i.kind, i.confidential, i.pinned, i.label, p.env_id, p.cat_id, i.body,                i.file_meta, i.blob_name, i.content_type, i.mime, i.size, i.created_at,                i.updated_at, i.last_used_at, i.use_count, i.deleted_at              FROM items i LEFT JOIN _placement p ON p.item_id = i.id ORDER BY i.rowid;
             DROP TABLE _placement;
             DROP TABLE items;
             ALTER TABLE items_v3 RENAME TO items;",
        )
        .map_err(sql)?;
        tx.execute_batch(SCHEMA_V3_TRAY).map_err(sql)?;
        let n = clips.len() as i64;
        for (i, c) in clips.iter().enumerate() {
            crate::clips::insert_clip(&s, &tx, c, n - i as i64)?;
        }
        for f in &files {
            legacy::insert_file(&s, &tx, f)?;
        }
        tx.execute_batch("PRAGMA user_version = 3;").map_err(sql)?;
        failpoint::hit(failpoint::MIGRATE3_BEFORE_COMMIT).map_err(|e| e.to_string())?;
        tx.commit().map_err(sql)
    })();

    if let Err(e) = res {
        if !failpoint::is_crash_msg(&e) {
            s.delete_blobs(written.iter());
        }
        return Err(e);
    }
    failpoint::hit(failpoint::MIGRATE3_AFTER_COMMIT).map_err(|e| e.to_string())?;
    finish_v3(paths);
    Ok(())
}

/// Delete every file in the blobs folder that no live record references:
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

# Quickboard — Domain Context

Quickboard is a local-first macOS "command board" (Tauri 2 + React 19): save
notes, links, snippets, images, and files; summon them over any app with
⌥Space and paste at the cursor. Everything is encrypted at rest on the user's
Mac; nothing touches a server.

Domain logic and persistence live in the UI-free `quickboard-core` crate
(`crates/quickboard-core`); the Tauri app (`src-tauri`) is a thin shell whose
commands call `quickboard_core::Core` and implement its platform traits
(ADR 0004). Rust files named below are in `crates/quickboard-core/src/`
unless prefixed with `src-tauri/`.

## Ubiquitous language

- **Item** — one saved thing (kind: `Text` or `File`; content type: note,
  link, code, image, file). Lives encrypted in SQLite (`store.rs`), file
  bodies as chunked encrypted blobs on disk (`blobs.rs`). Deleting one
  leaves a **tombstone**: the row keeps its id and timestamps, gets
  `deleted_at`, and loses every ciphertext and name; its blob is removed
  right after the commit (or by the startup sweep of orphan blobs).
- **Format v2** — the on-disk encryption format since v0.3.0 (ADR 0005;
  `migrate.rs`, `crypto.rs`, `blobs.rs`). Schema version is SQLite
  `user_version` (0 = v0.2.5, 2 = format v2, 3 = format v3); WAL;
  millisecond timestamps (the Tauri IPC still hands the webview seconds for
  Items). Every ciphertext carries a header (magic, version, key id) and is
  bound by AAD to its Item id, field, confidential flag and kind, so editing
  the database (flipping `confidential`, swapping bodies or blobs) makes it
  fail to decrypt.
- **Format v3** — schema 3: everything the webviews used to keep in
  localStorage or plaintext files is a core table (`taxonomy.rs`,
  `appearance.rs`, `clips.rs`, `tray.rs`, `kv.rs`). Non-Item rows are
  sealed with `Binding::record("<table>:<id>", field)`, so a value moved
  to another row fails to decrypt. Plaintext columns: ids, timestamps,
  flags, sizes, kinds, positions, owner kinds, settings keys, and the
  mime/content type of non-confidential Item files. Names, labels, values,
  appearance, settings, profile and lane names are ciphertext; covers,
  clip images, thumbnails and staged Tray files are encrypted blobs.
- **Migration** — numbered by `user_version`, run on open. A folder with
  data is first copied to a sibling `<data>.backup-v<from>-<ms>` snapshot;
  files that can't be in the SQLite transaction are written beside the old
  ones and switched over by the commit, so a failure or crash leaves the old
  data (or the finished new data) readable. Plaintext files a migration
  imports (2→3: `clips.enc` history, `staged/`, `$TMPDIR/quickboard-clip/`)
  are deleted only after its commit, and again at every later open.
  Deciding whether a folder holds data writes nothing: a non-empty `-wal`
  counts as data, otherwise the database is opened read-only, immutable.
- **Key check** — the `meta` row's key id plus a v2 ciphertext of a known
  constant. It tells a wrong key (`OpenError::WrongKey`) and a lost key
  (`OpenError::Recovery`: no keychain entry but the folder has data) from a
  first run.
- **Environment** — top-level board scope (e.g. Personal, Work); a row in
  `environments` (encrypted name, position). Every item belongs to exactly
  one, by id. Names are unique ignoring case. Deleting one moves its Items
  (merging same-named Categories) to another Environment in one
  transaction; an empty Environment persists until deleted.
- **Category** — folder within an Environment; a row in `categories`
  (encrypted name). Items reference it by id; "Uncategorized" is no row.
  The UI groups same-named Categories across Environments, so renames and
  deletes take a list of ids and run as one transaction (a rename onto an
  existing name merges). Folder tint, icon and baked ShaderGradient cover
  are **appearance** keyed by Category id.
- **Appearance** — per-Item content type, tint, icon; per-Category and
  per-Environment tint, icon and cover (`appearance` table, covers as
  encrypted blobs). Rows are deleted with their owner.
- **Settings / profile / flags** — encrypted `kv` rows (`kv.rs`). Unknown
  keys are dropped; a malformed value falls back to its default.
- **Confidential item** — Touch-ID-gated. The gate lives in core
  (`gate_confidential` in `gate.rs`, applied by `Core`'s egress operations
  through the `Authorizer` trait; Touch ID is `src-tauri/src/confidential.rs`):
  every egress path (reveal, copy, drag, paste) must authorize before any
  decrypt. Never add an egress path that reads the body first.
- **DEK** — the single data-encryption key (AES-256-GCM), stored in the macOS
  keychain through a `KeyProvider` (`src-tauri/src/keyring_dek.rs`). The
  policy is core's (`Core::open`): a new DEK is minted ONLY when the provider
  reports no entry AND the data folder holds no data; no entry with data is
  a recovery error, and any other error aborts startup. Never re-key.
- **Summon panel** — the ⌥Space launcher (`panel.html` window). A
  non-activating NSPanel (`src-tauri/src/summon.rs`): it takes keyboard without stealing
  app focus; paste re-activates the remembered app and synthesizes ⌘V.
- **Tray** — floating staging inbox (`tray.html` window, ⌥⇧Space) with two
  lanes: **Shelf** (curated drops, plus user-named lanes; `tray_entries`,
  `tray_lanes`) and **Clipboard** (rolling opt-in copy history). Removing
  entries or clips is a soft delete (`removed_at`) so Undo can restore
  them; removed rows are purged after 5 minutes and at every open.
  Committing a lane (`tray_commit`) saves its entries as Items, with their
  appearance, in one transaction: all or nothing.
- **Clipboard ring** — the one history core owns (`clips.rs`): bounded by
  count and by bytes (oldest out), dedupes an immediate repeat, labels
  text and numbers images ("Pasted image N") in core. Images and their
  thumbnails are encrypted blobs. Capture runs only while the setting is
  on (`Core::poll_clipboard`, driven by `src-tauri/src/pasteboard.rs`).
- **Self-write** — Quickboard's own pasteboard writes go through the
  `Pasteboard` trait, which returns the pasteboard change number; the
  watcher skips exactly those change numbers. No value is kept for this.
- **Staged file** — bytes dropped on the Tray, kept as an encrypted blob
  of the entry. Drag-out decrypts into `$TMPDIR/quickboard-drag/` and the
  file is deleted when the drag ends (`release_drag_files`); the folder is
  also swept at every open (`staging.rs`).
- **One-time import** — on the first v0.3 launch the main window sends
  every legacy localStorage key, raw, in one `import_legacy` call
  (`legacy.rs`); core maps them in one transaction and records
  `meta.legacy_import_at`, ignoring later calls. The webview clears the
  keys only after core confirms (`src/lib/legacy-import.ts`).

## Windows & sync

Three webview windows (main / summon / tray) each render a cache of core
state. Core is the only source of truth: every write emits a change event
(`events.rs`: `items`, `taxonomy`, `appearance`, `clips`, `tray`,
`settings`) after its transaction commits, and `src-tauri/src/lib.rs`
forwards each to all windows as `core:<kind>`. Each window refetches what
the event names (`src/lib/core-store.ts`). Windows don't message each
other and nothing is shared through localStorage. Any new mutation must go
through core and the wrappers in `src/lib/ipc.ts`.

## Invariants worth defending in review

1. Confidential bytes never leave core without `gate_confidential`.
2. The DEK is never minted or overwritten unless the provider reports no
   entry and the data folder is empty.
3. Plaintext never persists: everything is in encrypted tables or blobs,
   drag-out decrypts are deleted when the drag ends and swept at open, and
   localStorage is only read once for the import. (Migration snapshots are
   the exception by design: they keep the pre-migration folder as it was.)
4. The summon panel never activates the app (focus stays where the user was).
5. Versions in `tauri.conf.json`, `package.json`, `Cargo.toml` move together
   (release.sh enforces).
6. Files are never overwritten in place: write a temp file, fsync, rename.

Decisions with lasting consequences are recorded in `docs/adr/`.

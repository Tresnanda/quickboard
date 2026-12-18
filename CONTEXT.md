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
- **Use / "most recent"** — every successful copy, paste or drag-out of an
  Item (`copy_item`, `file_to_temp`, a Tray Item entry's paste) stamps
  `last_used_at` and bumps `use_count` (`Core::record_use`); `updated_at`
  is for edits only. Boards sort by `last_used_at || created_at`. Clips
  have no use record: they stay in capture order.
- **Format v2** — the on-disk encryption format since v0.3.0 (ADR 0005;
  `migrate.rs`, `crypto.rs`, `blobs.rs`). Schema version is SQLite
  `user_version` (0 = v0.2.5, 2 = format v2, 3 = format v3, 4 = format
  v4, 5 = format v5); WAL;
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
- **Format v4** — v3 plus the recovery key columns in `meta` and the
  `snapshots` table (migration 3→4 is schema only).
- **Format v5** — v4 plus the `cover_cache` table (generated covers);
  migration 4→5 also writes cover style Silk into every Category's sealed
  appearance, keeping its tint, icon and cover image.
- **Migration** — numbered by `user_version`, run on open. A folder with
  data is first copied to a sibling `<data>.backup-v<from>-<ms>` snapshot;
  files that can't be in the SQLite transaction are written beside the old
  ones and switched over by the commit, so a failure or crash leaves the old
  data (or the finished new data) readable. Plaintext files a migration
  imports (2→3: `clips.enc` history, `staged/`, `$TMPDIR/quickboard-clip/`)
  are deleted only after its commit, and again at every later open.
  Deciding whether a folder holds data writes nothing: a non-empty `-wal`
  counts as data, otherwise the database is opened read-only, immutable.
- **Quarantine** — what a migration can't decrypt (a row, its blob, a
  Clipboard history file) doesn't abort it: it goes to
  `<data>/quarantine/<ms>-v<from>-v<to>/` with a `manifest.json` (ids and
  reasons only), row dumps sealed with the DEK (v0.2.5 rows hold plaintext
  labels) and raw blob copies (`quarantine.rs`). The rest migrates. The
  folder is built as `.partial` and kept only if the migration's commit
  happened (`settle` at every open); a failure of the migration itself
  still changes nothing. The UI shows the count once
  (`quarantine_notice`, marked seen in the manifest).
- **Snapshot retention** — a successful migration records its snapshot in
  `snapshots`; the first open 14 or more days later deletes that folder.
  Snapshots of failed migrations are never recorded, so never deleted
  automatically. Only names of the form `<data>.backup-v<n>-<n>` are ever
  deleted.
- **Key check** — the `meta` row's key id plus a v2 ciphertext of a known
  constant. It tells a wrong key (`OpenError::WrongKey`) and a lost key
  (`OpenError::Recovery`: no keychain entry but the folder has data) from a
  first run.
- **Recovery key** — a code the user saves once (Settings → Recovery key,
  Touch ID first): 28 Crockford Base32 symbols in groups of four, 130
  random bits plus two typo-check symbols. Argon2id (64 MiB, 3 passes, 1
  lane; parameters stored with it) turns it into a key that wraps the DEK
  (AES-256-GCM, AAD binds key id, parameters and salt); `meta` holds salt,
  parameters, wrapped DEK, created and confirmed-saved times
  (`recovery.rs`). Making a new one replaces it, so the old code stops
  working. On `OpenError::Recovery` the app shows the **recovery screen**
  (`src/components/RecoveryScreen.tsx`): `Core::restore_from_recovery_key`
  unwraps, proves the DEK against the key check and stores it through the
  `KeyProvider`, writing nothing to the data folder; then the app
  restarts.
- **Environment** — top-level board scope (e.g. Personal, Work); a row in
  `environments` (encrypted name, position). Every item belongs to exactly
  one, by id. Names are unique ignoring case. Deleting one moves its Items
  (merging same-named Categories) to another Environment in one
  transaction; an empty Environment persists until deleted.
- **Category** — folder within an Environment; a row in `categories`
  (encrypted name). Items reference it by id; "Uncategorized" is no row.
  The UI groups same-named Categories across Environments, so renames and
  deletes take a list of ids and run as one transaction (a rename onto an
  existing name merges). Folder tint, icon, cover image and cover style
  are **appearance** keyed by Category id.
- **Appearance** — per-Item content type, tint, icon; per-Category and
  per-Environment tint, icon, cover image, cover style and Dither hue
  source (`appearance` table, cover images as encrypted blobs). Rows are
  deleted with their owner.
- **Generated cover** — what a Category, Environment or the avatar shows
  without a cover image: drawn on the CPU by `covers/` in one of two
  **cover styles**, **Silk** (default: pastel mesh, one to three soft
  satin folds, film grain; since 2026-12-19 the warm tints Sand, Amber and
  Clay sweep orange to coral, not into yellow) or **Dither** (after the owner's `dither-shot` script: palette
  from one hue, 40-step ramp, glow, hash + Bayer dither; since 2026-12-19 its
  palette departs from the script: OKLab ramp, deeper tinted dark end,
  slight hue turn). A pure function
  of style, colour source (the tint, unset: the name's default tint; or a
  photo's dominant hue), pixel size and a seed (FNV-1a of the lowercased
  name, so same-named Categories match), byte-identical on every platform
  (own `sin`/`exp`/`ln`, no libm). `Core::cover_image` /
  `category_cover` / `avatar_cover` draw on first request and cache the
  PNG as an encrypted blob in `cover_cache`, keyed by owner and size, with
  the sealed render key (style, source, seed, `RENDERER_VERSION`); a
  changed key draws again. A cover image (avatar: profile photo) wins over
  the generated cover, except a Dither cover with hue source `photo`,
  which takes the image's hue instead of showing it. Cached rows go with
  their owner. Bump `RENDERER_VERSION` whenever a spec's pixels change.
- **Settings / profile / flags** — encrypted `kv` rows (`kv.rs`). Unknown
  keys are dropped; a malformed value falls back to its default.
- **Confidential item** — Touch-ID-gated. The gate lives in core
  (`gate_confidential` in `gate.rs`, applied by `Core`'s egress operations
  through the `Authorizer` trait; Touch ID is `src-tauri/src/confidential.rs`):
  every egress path (reveal, copy, drag, paste) must authorize before any
  decrypt. Never add an egress path that reads the body first. Editing a
  Confidential item, clearing its flag included, authorizes too
  (`Core::update_item`); marking an item Confidential never prompts.
- **DEK** — the single data-encryption key (AES-256-GCM), stored in the macOS
  keychain through a `KeyProvider` (`src-tauri/src/keyring_dek.rs`). The
  policy is core's (`Core::open`): a new DEK is minted ONLY when the provider
  reports no entry AND the data folder holds no data; no entry with data is
  a recovery error, and any other error aborts startup. Never re-key. In
  memory it is a `DataKey`: not `Copy`, lent by reference, wiped on drop.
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
   entry and the data folder is empty. The one other write is a recovery
   restore: only when the provider has no entry, and only a DEK the
   recovery key unwrapped and the key check accepted.
3. Plaintext never persists: everything is in encrypted tables or blobs,
   drag-out decrypts are deleted when the drag ends and swept at open, and
   localStorage is only read once for the import. (Migration snapshots are
   the exception by design: they keep the pre-migration folder as it was,
   for 14 days after a successful migration.)
4. The summon panel never activates the app (focus stays where the user was).
5. Versions in `tauri.conf.json`, `package.json`, `src-tauri/Cargo.toml`
   and `Cargo.lock` move together (release.sh enforces).
6. Files are never overwritten in place: write a temp file, fsync, rename.
7. Paste-at-cursor never sleeps on the main thread: waits run on a worker,
   only the AppKit calls hop to the main thread (`paste_at_cursor`).

Decisions with lasting consequences are recorded in `docs/adr/`.

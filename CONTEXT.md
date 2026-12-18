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
- **Format v2** — the on-disk format since v0.3.0 (ADR 0005; `migrate.rs`,
  `crypto.rs`, `blobs.rs`). Schema version is SQLite `user_version` (0 =
  v0.2.5, 2 = format v2); WAL; millisecond timestamps (the Tauri IPC still
  hands the webview seconds). Every ciphertext carries a header (magic,
  version, key id) and is bound by AAD to its Item id, field, confidential
  flag and kind, so editing the database (flipping `confidential`, swapping
  bodies or blobs) makes it fail to decrypt. Plaintext columns: ids,
  timestamps, flags, sizes, kinds, mime/content type of non-confidential
  files, and (until M1c) Category and Environment names.
- **Migration** — numbered by `user_version`, run on open. A folder with
  data is first copied to a sibling `<data>.backup-v<from>-<ms>` snapshot;
  files that can't be in the SQLite transaction are written beside the old
  ones and switched over by the commit, so a failure or crash leaves the old
  data (or the finished new data) readable.
- **Key check** — the `meta` row's key id plus a v2 ciphertext of a known
  constant. It tells a wrong key (`OpenError::WrongKey`) and a lost key
  (`OpenError::Recovery`: no keychain entry but the folder has data) from a
  first run.
- **Environment** — top-level board scope (e.g. Personal, Work). Every item
  belongs to exactly one.
- **Category** — folder within an environment. Cards get baked
  ShaderGradient covers keyed by name.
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
  lanes: **Shelf** (curated drops) and **Clipboard** (rolling opt-in copy
  history, encrypted at rest in `clips.enc`, `history.rs`; written
  atomically, and a file that fails to decrypt is moved aside to
  `clips.enc.corrupt-<ms>`, never overwritten). Committing a lane
  batch-saves to the board.
- **Staged file** — tray-dropped bytes parked in app-data `staged/`
  (durable), swept on startup when unreferenced. Drag-out decrypts into
  `$TMPDIR/quickboard-drag/`, also swept on startup (`staging.rs`).

## Windows & sync

Three webview windows (main / summon / tray) each mount their own React
state. Board changes broadcast `board:changed` (source-tagged; self-skipped;
debounced) and clipboard changes broadcast `clips:changed`. Any new mutation
must go through the wrappers in `src/lib/ipc.ts`.

## Invariants worth defending in review

1. Confidential bytes never leave core without `gate_confidential`.
2. The DEK is never minted or overwritten unless the provider reports no
   entry and the data folder is empty.
3. Plaintext never persists: clipboard history is encrypted, temp decrypts
   are swept, localStorage holds no secrets. (Migration snapshots are the
   exception by design: they keep the pre-migration folder as it was.)
4. The summon panel never activates the app (focus stays where the user was).
5. Versions in `tauri.conf.json`, `package.json`, `Cargo.toml` move together
   (release.sh enforces).
6. Files are never overwritten in place: write a temp file, fsync, rename.

Decisions with lasting consequences are recorded in `docs/adr/`.

# 0005 — On-disk format v2 and migration rules

**Status:** Accepted (2026-12-18) · Spec: #7

## Context

A December 2026 review found data-loss and privacy flaws: a missing keychain
entry minted a new DEK over existing data, files were overwritten in place,
ciphertexts weren't bound to their rows, deleted Items left their blobs behind,
and Tray contents, settings and appearance lived in webview localStorage (which
a native UI can't read).

## Decision

Format changes are allowed, under these rules: snapshot the data folder first;
migrations are numbered (schema `user_version`), run in a transaction, and are
tested against v0.2.5 fixture data; a failed migration leaves old data
untouched.

Two refinements (2026-12-19):

- **Quarantine, don't block.** A row or blob that can't be read during a
  migration (almost certainly already unreadable before it) doesn't abort the
  upgrade. Its raw data moves to `quarantine/` inside the data folder, the rest
  migrates, and the app shows one notice. A failure of the migration itself
  still leaves old data untouched.
- **Snapshot retention.** The newest snapshot from a successful migration is
  kept for 14 days, then deleted at the next launch. A snapshot from a failed
  migration is never deleted automatically. (v0.2.5 snapshots hold plaintext
  labels, so they shouldn't live forever.)

Format v2 (shipped in v0.3.0, still on Tauri):

- `meta` table with key id and a key-check value; a missing key with existing
  data is a recovery error, never a new DEK.
- Ciphertext header (magic, version, key id) plus AAD binding format version,
  Item id, field, confidential flag and kind.
- Labels, Category and Environment names encrypted; plaintext is limited to
  ids, timestamps, flags, sizes and kinds.
- Environments, Categories and appearance as real tables; WAL; millisecond
  timestamps; tombstones that also delete blobs.
- Chunked blobs written atomically (temp file, sync, rename).
- Clipboard history, Tray, staged files and image clips in encrypted storage;
  localStorage imported once from the v0.3.0 Tauri frontend.
- Recovery key: DEK wrapped under an Argon2id-derived key, stored in `meta`.
- No sync fields until sync is designed.

Bundle id, keychain service/account and data path stay unchanged so the
keychain entry carries over.

Signing moves, once, in v0.3.0, from the self-signed "Quickboard Self-Signed"
certificate (no Team ID) to the owner's personal Apple Development identity
(free personal team 2QXMBZ35DX, not the BeMe company team). Without a Team ID,
macOS ties keychain access to each exact binary, so every update prompted for
the keychain password (M0b, docs/m0/m0b-rune-spike.md). With a Team ID, access
follows the team. Cost: one keychain prompt and one Accessibility re-grant at
v0.3.0; later builds, Rune v1.0.0 included, should be silent (re-verify at
v0.3.0). Gatekeeper behaviour for new installs is unchanged (still not
notarized); a paid Developer ID remains a separate, later decision.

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

Bundle id, keychain service/account, data path and signing certificate stay
unchanged so the keychain entry and Accessibility permission carry over.

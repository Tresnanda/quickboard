# v0.2.5 fixture data folder

A Quickboard app-data folder in the v0.2.5 on-disk format, used by the
format-v2 migration tests (spec #7, ADR 0005).

- `data/`: the folder as v0.2.5 leaves it: `quickboard.db` (no `meta`,
  `user_version` 0, plaintext labels, second timestamps, v1 ciphertexts
  `nonce || ct+tag` with no AAD), `blobs/<item id>.bin` (one v1 ciphertext per
  file, one of them larger than 1 MiB) and `clips.enc` (the Clipboard history
  JSON as a v1 ciphertext).
- `manifest.json`: the expected plaintext of every Item and the clips buffer.
  File bytes are `pattern(seed, size)` (see the generator).
- The DEK is the 32 ASCII bytes `quickboard-v0.2.5-fixture-key-32` (also in
  the manifest's `key`).

Made with `examples/make_v025_fixture.rs` (commit 604efed) while it called the
unchanged v0.2.5 `store::Store`; the example now carries those v0.2.5 writes
itself, since format v2 made the store private. Never regenerate the fixture
casually: it must stay what a v0.2.5 install wrote.

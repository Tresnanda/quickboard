# localStorage export fixture

What the v0.3.0 main window sends to `import_legacy` on first launch: every
legacy localStorage key with its raw string value (fake data). It belongs
with the v0.2.5 data fixture in `../v025`: the appearance and Tray entries
reference that fixture's Item ids, Categories and Environments.

- `$DATA` and `$TMP` in Tray file paths stand for the data folder and the OS
  temp folder; the tests substitute them. The tests also create the two
  plaintext files those entries name (`$DATA/staged/18f0a/receipt-fixture.png`,
  `$TMP/quickboard-clip/18f0b/clip.png`) before the first open, so the 2→3
  migration imports them as legacy files. `reaped-long-ago.pdf` is
  deliberately missing (its entry is skipped, as the old startup prune did).
- Deliberate edge cases: an appearance and a Tray reference for a deleted
  Item, an `env:` appearance for an Environment that no longer exists, an
  unknown settings key, a transient Tray entry (dropped), and the
  suppression keys (retired, never imported).

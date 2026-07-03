# Mobile Companion + Multi-Device Sync — Design

**Date:** 2026-07-03
**Status:** Approved direction, pending spec review
**Supersedes:** DIR-02 (encrypted archive — absorbed as the key-export/pairing machinery) and DIR-04 (sync spike) from the 2026-07 improve run (`plans/README.md`).

## Goal

Native mobile companion apps (iOS + Android) with full two-way sync of quickboard data between phone and desktop, without weakening the existing security posture: end-to-end encrypted, the relay never sees plaintext or keys.

## Decisions (locked with user)

| Decision | Choice |
|---|---|
| Mobile role | Full two-way companion (browse, search, copy, add, edit) |
| Platforms | iOS (Swift) + Android (Kotlin), native — not Tauri mobile |
| Transport | Cloud relay, E2E encrypted |
| Relay host | Cloudflare Workers + D1 (sync log) + Durable Objects (realtime push), free tier |
| Sync scope | Everything: board/shelf items, confidential items (as ciphertext), clipboard history |
| Conflict model | Last-writer-wins per item + tombstones (items are discrete blobs, no CRDT needed) |
| Shared crypto | One Rust core (item crypto + sync logic) compiled for all platforms via UniFFI |

### Why these

- **Native mobile over Tauri mobile:** Tauri's mobile story is youngest exactly where this app needs depth — share extensions, biometric keystore access, background behavior. User is comfortable writing Swift/Kotlin.
- **Cloudflare over Supabase:** both have free tiers, but Supabase free projects pause after 7 days of inactivity → sync silently dies until manually restored. Cloudflare's free tier (100k req/day, D1, Durable Objects with websockets) never pauses and needs no card. The relay can be Rust compiled to WASM if desired.
- **LWW over CRDT:** quickboard items are discrete encrypted blobs, not collaboratively edited documents. Per-item `updated_at` + delete tombstones is sufficient and vastly simpler.
- **Everything syncs, including clipboard history:** user's explicit call, made aware of the platform constraint below.

## Known platform constraint (expectation-setting)

Phones cannot watch the clipboard in the background (iOS: no background access at all; Android 10+: foreground-only). So clipboard-history sync is effectively:

- **Mac → phone:** full stream. Copy on Mac, it appears in the phone's clip lane.
- **Phone → Mac:** only clips explicitly captured via the app in foreground, the share sheet, or (future) a custom keyboard.

Board items are fully two-way.

## Architecture

```
 macOS (Tauri)          Cloudflare (free tier)           iOS (Swift) / Android (Kotlin)
┌──────────────┐      ┌──────────────────────────┐      ┌────────────────────────────┐
│ existing app │      │ Worker (HTTP API)        │      │ native UI                  │
│  + sync      │◄────►│  D1: sync_log (cipher-   │◄────►│  + sync engine (shared     │
│    engine    │  ws  │      text records)       │  ws  │    Rust core via UniFFI)   │
│ (Rust, hooks │      │  Durable Object: per-    │      │  local encrypted cache     │
│ board:changed│      │      user push channel   │      │  Keychain/Keystore + bio   │
└──────────────┘      └──────────────────────────┘      └────────────────────────────┘
        keys never leave devices; relay stores/relays ciphertext only
```

### Key sharing (the load-bearing part)

The DEK currently lives only in the macOS keychain (`keyring_dek.rs`). Pairing flow:

1. Mac displays a QR code containing a one-time ephemeral key-exchange secret (short-lived, single-use).
2. Phone scans it; devices perform a key exchange **through the relay as a dumb pipe** (relay sees only opaque handshake blobs).
3. The DEK is wrapped for the new device and delivered; the phone stores it in the iOS Keychain (Secure Enclave, Face ID-gated) / Android Keystore (biometric-gated).
4. A passphrase-wrapped recovery export (the old DIR-02 idea) is offered as the escape hatch when no paired device is available.

The relay authenticates devices (per-device token minted at pairing) but can never decrypt content.

### Sync model

- Append-oriented `sync_log` in D1: `(user_id, device_id, item_id, seq, op, ciphertext, updated_at)`.
- Each device tracks its last-seen `seq`; pull is "give me everything after seq N", push is idempotent upsert.
- Item ops: upsert / delete (tombstone). LWW by `updated_at` per item.
- Clipboard history: append-only per device, merged by timestamp — no conflicts possible.
- Realtime: each user has a Durable Object; connected devices hold a websocket to it; a push from any device fans out "wake up and pull" to the others. Offline devices catch up on next launch.
- Large payloads (images/files): ciphertext blobs, chunked if needed; the item record carries a content hash so unchanged blobs are never re-uploaded.

### Desktop changes

New `sync` module in `src-tauri/src/` hooking the existing `board:changed` / `clips:changed` plumbing (source-tagged, debounced — same discipline as cross-window sync). Settings gains a Devices pane: pair (show QR), list, revoke. Sync is opt-in; the app works exactly as today with sync off.

### Mobile apps (per platform)

Pairing (QR scan) · local encrypted cache (offline-capable) · board/shelf browse + search · copy to clipboard · add/edit items · share sheet / share extension for capture · biometric gate for confidential items · clip lane (read Mac's stream, capture-in-foreground for own).

The crypto + sync-protocol core is a shared Rust library (UniFFI bindings for Swift/Kotlin; the desktop app links it directly), so the AES-256-GCM item format and sync semantics are implemented exactly once.

## Error handling

- Relay unreachable → queue locally, retry with backoff; app remains fully functional offline.
- Auth token revoked (device unpaired) → sync stops, local data stays decryptable until user wipes; UI shows "unpaired" state.
- Clock skew (LWW hazard) → `updated_at` is set by the writing device but ties break by `(updated_at, device_id)`; a skewed clock can lose a race, never corrupt.
- Partial blob upload → content-hash check on pull; incomplete blobs are re-fetched, never rendered.

## Testing

- Shared Rust core: unit tests for crypto round-trips and sync-log merge (incl. tombstone-vs-update races) — this is where correctness lives, test it hard.
- Worker: miniflare/vitest integration tests for push/pull/seq semantics.
- Desktop: extend existing Rust test suite for the sync module's hook into store.rs.
- End-to-end: two simulated devices sync through a local Worker; assert convergence.

## Build order (each its own spec → plan → implementation cycle)

1. **Protocol + pairing spike** — shared Rust core: item record format on the wire, key exchange, DEK wrapping, recovery export. No UI. *(absorbs DIR-02)*
2. **Relay** — Cloudflare Worker + D1 + Durable Object, deployed on free tier.
3. **Desktop sync engine** — Mac ↔ relay, Devices settings pane.
4. **iOS app** — Swift, first mobile client.
5. **Android app** — Kotlin, port of the iOS feature set.

Milestones 1–3 already deliver value solo (encrypted off-device backup + a second Mac could sync). This is the largest project quickboard has attempted — weeks, not days.

## Out of scope (v1)

- Web client, Windows/Linux desktop.
- Custom mobile keyboard for clipboard capture (future clipboard-lane enhancement).
- Sharing/multi-user — this is single-user, multi-device only.
- P2P/local-network transport (revisit only if relay proves annoying).

## Maintenance notes

- The shared Rust core becomes the single source of truth for item crypto — future changes to the item format must go through it, not `store.rs` directly (store.rs migrates to consuming it in milestone 1 or 3).
- Cloudflare free-tier limits (100k req/day, D1 5M reads/day) are ~1000× personal usage; if the app ever gets users, the relay needs a paid plan and rate limiting — not a v1 concern.
- Deferred refactors (`plans/README.md`): the commands.rs module split would ideally land before milestone 3 touches it, but is not a hard blocker.

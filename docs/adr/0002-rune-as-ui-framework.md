# 0002 — Rune replaces Tauri + React as the UI framework

**Status:** Accepted (2026-12-18) · Spec: #7

## Context

Quickboard ran three webviews (main board, Summon panel, Tray), each with its
own state, synced by broadcast events, with real data in each webview's
localStorage. The goals for the next stage are performance (a lighter, instant
Summon panel), cross-platform support (Windows, Linux), and UI that agents can
run and check headless.

## Decision

Rebuild the UI on Rune (github.com/anomalyco/rune), a native GPU-rendered Rust
UI framework: one process, no webview, no IPC. Rune is pinned to one exact
commit of `dev` and bumped on purpose (at most every 2–4 weeks, each bump its
own commit with a headless screenshot comparison). Rune's own pieces (updater,
credentials, clipboard, tray, shortcuts, login item, drag-out) are used freely.

## Consequences

- Rune is pre-release, churns heavily, has a tiny maintainer team, and doesn't
  take PRs. The owner accepted this risk. All Rune code stays in the app crate,
  so if Rune fails only the UI is lost; `quickboard-core` survives.
- Touch ID (user presence) and synthetic paste aren't provided by Rune on
  desktop; quickboard implements them itself (see 0004).
- Covers become static Silk/Dither renders from core; three.js goes away.

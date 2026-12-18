# 0003 — Migrate in a workspace on `main`, not on a long-lived branch

**Status:** Accepted (2026-12-18) · Spec: #7

## Context

The Rune rewrite takes several milestones, during which the Tauri app must keep
shipping fixes. A long-lived branch would diverge and end in a painful merge.

## Decision

The repo becomes a Cargo workspace: `quickboard-core` (no UI), the Rune app,
and the Tauri app until the v1.0.0 switch. Both apps build from `main`. The
Tauri app only takes bug fixes. A dogfood Rune build uses its own bundle id,
data folder and keychain entry, plus a dev command that copies real data in.
At the switch, the release script points at the Rune app and the Tauri app
and React frontend are deleted.

## Consequences

- No merges between UI stacks; every agent works on `main`.
- Core changes ship under the Tauri UI first (v0.3.0), so data-layer risk and
  UI risk never land in the same release.

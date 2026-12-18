# 0004 — Four platform interfaces in core

**Status:** Accepted (2026-12-18) · Spec: #7

## Context

The backend assumed macOS everywhere (AppKit, NSPasteboard, keychain,
LocalAuthentication, a hard-coded ⌘V keycode). Quickboard is going to Windows
and Linux, where each of these works differently or, on GNOME Wayland, only
partly.

## Decision

`quickboard-core` defines four traits; each platform implements them:

- **Key provider:** load or store the 32-byte DEK (macOS keychain, Windows
  Credential Manager, Linux Secret Service).
- **Pasteboard:** write (returning a change number), watch captures, report
  offered types.
- **Paster:** remember the previous foreground app, restore it, send the paste
  keystroke (CGEvent, SendInput, XTest, RemoteDesktop portal + libei). Never
  sleep on the UI thread.
- **Authorizer:** user presence (Touch ID per 0001, Windows Hello, polkit).

The confidential gate is enforced inside core operations through the
Authorizer, never in the UI. Tests use in-memory fakes of all four.

## Consequences

- A new platform means implementing four traits, not rewriting the app.
- GNOME Wayland starts in reduced mode (focused-only history, portal paste,
  AppIndicator tray) until a companion Shell extension exists.

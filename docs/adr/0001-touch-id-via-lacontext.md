# 0001 — Touch ID gate via LocalAuthentication, not keychain access control

**Status:** Accepted (2026-06, verified on hardware)

## Context

Confidential items need a biometric check before any decrypt. The obvious
route is to store a secret in the keychain with `kSecAccessControlUserPresence`
and let the keychain read raise the Touch ID prompt. Under an unsigned
`tauri dev` build that read fails with `-34018 errSecMissingEntitlement`:
macOS only lets signed apps with a `keychain-access-groups` entitlement touch
access-controlled keychain items, so no prompt ever appears.

## Decision

Call LocalAuthentication directly (`LAContext.evaluatePolicy`, biometrics with
device-password fallback) through `robius-authentication` (exact-pinned), in
`src-tauri/src/confidential.rs`. The biometric is a user-presence check in
front of the DEK; the DEK itself stays in the plain keychain entry
(`keyring_dek.rs`). The check runs off the IPC thread
(`spawn_blocking`), because a synchronous command made the UI lag after a
successful scan.

## Consequences

- Works in unsigned dev builds and needs no entitlement.
- The gate is enforced in our code (`gate_confidential`), not by the OS: every
  egress path must call it before decrypting.
- Don't "upgrade" back to keychain ACLs without a signed dev setup; it breaks
  `tauri dev`.

// The one-time import of everything the old webviews kept in localStorage.
// Only the main window runs it, on the first launch of v0.3.0: it collects
// every legacy key (raw strings), hands them to core in one call, and clears
// them only after core confirms. If core fails, nothing is cleared and the
// app carries on with what the format migration already moved. This is the
// only code that touches localStorage.

import { importLegacy } from "./ipc";

/** Every key the old frontend wrote (core reads or retires each one). */
export const LEGACY_KEYS = [
  "qb:appearance:v1",
  "qb_environments_v1",
  "qb_settings_v1",
  "qb_profile_v1",
  "qb_tray_v1",
  "qb_tray_lanes_v1",
  "qb_tray_seen_v1",
  "qb_onboarded_v1",
  "qb_welcomed_v1",
  "qb_clipboard_img_seq_v1",
  "qb_clipboard_img_suppress_v1",
  "qb_clipboard_suppress_v1",
  "qb_clipboard_v1",
] as const;

type KeyValueStore = Pick<Storage, "getItem" | "removeItem">;

/** Import the legacy keys found in `storage` and clear them once core has
 * them (or already had them). Returns whether core reports the import done. */
export async function importLegacyStorage(storage: KeyValueStore, send: typeof importLegacy = importLegacy): Promise<boolean> {
  const found: Record<string, string> = {};
  for (const k of LEGACY_KEYS) {
    const v = storage.getItem(k);
    if (v !== null) found[k] = v;
  }
  try {
    await send(JSON.stringify(found));
  } catch {
    return false; // keep every key; core changed nothing
  }
  for (const k of Object.keys(found)) storage.removeItem(k);
  return true;
}

export function runLegacyImport(): Promise<boolean> {
  try {
    return importLegacyStorage(window.localStorage);
  } catch {
    return Promise.resolve(false);
  }
}

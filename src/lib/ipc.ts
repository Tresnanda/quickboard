// The single wrapper layer over the Tauri commands. Every read and write of
// persistent data goes through here to quickboard-core; the webviews keep no
// persistent state of their own. Core announces every change as a `core:*`
// event (see onCoreEvent), which is how the three windows stay in sync.

import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import type { Item } from "./types";
import type { Settings } from "./settings";
import type { Profile } from "./profile";
import type { Flags } from "./flags";

// --- Events -----------------------------------------------------------------

export type CoreEvent = "items" | "taxonomy" | "appearance" | "clips" | "tray" | "settings";

/** Call `cb` whenever core reports a change of one of `events`. Returns an
 * unsubscribe function. Outside Tauri (tests) it does nothing. */
export function onCoreEvent(events: CoreEvent[], cb: (event: CoreEvent) => void): () => void {
  const offs: Array<() => void> = [];
  let closed = false;
  for (const ev of events) {
    try {
      void listen(`core:${ev}`, () => cb(ev))
        .then((off) => (closed ? off() : offs.push(off)))
        .catch(() => {});
    } catch {
      /* not running inside Tauri */
    }
  }
  return () => {
    closed = true;
    offs.splice(0).forEach((off) => off());
  };
}

// --- Items --------------------------------------------------------------------

export const listItems = () => invoke<Item[]>("list_items");
export const addText = (label: string, category: string, environment: string, confidential: boolean, value: string) =>
  invoke<string>("add_text_item", { label, category, environment, confidential, value });
export const addFile = (label: string, category: string, environment: string, confidential: boolean, srcPath: string) =>
  invoke<string>("add_file_item", { label, category, environment, confidential, srcPath });
export const setEnvironment = (id: string, environment: string) => invoke<void>("set_environment", { id, environment });
export const updateItem = (id: string, label: string, category: string, environment: string, confidential: boolean, value: string | null) =>
  invoke<void>("update_item", { id, label, category, environment, confidential, value });
export const setPinned = (id: string, pinned: boolean) => invoke<void>("set_pinned", { id, pinned });
export const deleteItem = (id: string) => invoke<void>("delete_item", { id });
export const getTextValue = (id: string) => invoke<string>("get_text_value", { id });
export const getImageDataUrl = (id: string) => invoke<string>("get_image_data_url", { id });
/** Put an Item on the pasteboard (gated); clipboard history skips the write. */
export const copyItem = (id: string) => invoke<void>("copy_item", { id });
/** Decrypt a file Item for drag-out; release the path when the drag ends. */
export const fileToTemp = (id: string) => invoke<string>("file_to_temp", { id });
export const readImageAsDataUrl = (path: string) => invoke<string>("read_image_as_data_url", { path });

// --- Environments, Categories, appearance -----------------------------------------

export type Environment = { id: string; name: string; position: number; created_at: number; updated_at: number };
export type Category = { id: string; environment_id: string; name: string; created_at: number; updated_at: number };
export type OwnerKind = "item" | "category" | "environment";
export type AppearanceFields = { tint?: string; icon?: string; contentType?: string };
/** `cover` is a version token; fetch the image with getCover. */
export type AppearanceEntry = AppearanceFields & { kind: OwnerKind; id: string; cover?: string };
/** `undefined` leaves a field alone, `null` clears it. */
export type AppearancePatch = { tint?: string | null; icon?: string | null; contentType?: string | null };

export const listEnvironments = () => invoke<Environment[]>("list_environments");
export const listCategories = () => invoke<Category[]>("list_categories");
export const createEnvironment = (name: string) => invoke<string>("create_environment", { name });
export const renameEnvironment = (id: string, name: string) => invoke<void>("rename_environment", { id, name });
/** Delete an Environment; its Items (and Categories) move to `reassignTo` (a name). */
export const deleteEnvironment = (id: string, reassignTo: string) => invoke<void>("delete_environment", { id, reassignTo });
/** Rename one folder (possibly in several Environments) in one transaction. */
export const renameCategories = (ids: string[], name: string) => invoke<void>("rename_categories", { ids, name });
export const deleteCategories = (ids: string[]) => invoke<void>("delete_categories", { ids });
export const listAppearance = () => invoke<AppearanceEntry[]>("list_appearance");
export const setAppearance = (kind: OwnerKind, id: string, patch: AppearancePatch) => invoke<void>("set_appearance", { kind, id, patch });
export const setCover = (kind: OwnerKind, id: string, dataUrl: string | null) => invoke<void>("set_cover", { kind, id, dataUrl });
export const getCover = (kind: OwnerKind, id: string) => invoke<string | null>("get_cover", { kind, id });

// --- Settings, profile, flags, one-time import ------------------------------------

export const getSettings = () => invoke<Settings>("get_settings");
export const updateSettings = (patch: Partial<Settings>) => invoke<Settings>("update_settings", { patch });
export const getProfile = () => invoke<Profile>("get_profile");
/** `undefined` leaves a field alone, `null` clears photo/status. */
export const updateProfile = (patch: { [K in keyof Profile]?: Profile[K] | null }) => invoke<Profile>("update_profile", { patch });
export const getFlags = () => invoke<Flags>("get_flags");
export const updateFlags = (patch: Partial<Flags>) => invoke<Flags>("update_flags", { patch });
export type LegacyImport = { imported: boolean; environments: number; appearances: number; trayEntries: number; lanes: number; clips: number; skipped: number };
/** The main window's one-time import of the old localStorage values. */
export const importLegacy = (json: string) => invoke<LegacyImport>("import_legacy", { json });

// --- Clipboard history ------------------------------------------------------------

export type ClipRecord = {
  id: string;
  kind: "text" | "image";
  label: string;
  value?: string | null;
  isUrl: boolean;
  sourceApp?: string | null;
  mime?: string | null;
  capturedAt: number; // ms
  hasImage: boolean;
  hasThumb: boolean;
};

export const listClips = () => invoke<ClipRecord[]>("list_clips");
export const removeClips = (ids: string[]) => invoke<void>("remove_clips", { ids });
/** Remove clips captured at or after `sinceMs`, or all; returns the removed ids. */
export const clearClips = (sinceMs: number | null) => invoke<string[]>("clear_clips", { since: sinceMs });
export const restoreClips = (ids: string[]) => invoke<void>("restore_clips", { ids });
export const clipThumbnail = (id: string) => invoke<string>("clip_thumbnail", { id });
export const clipImage = (id: string) => invoke<string>("clip_image", { id });
export const clipToTemp = (id: string) => invoke<string>("clip_to_temp", { id });
export const copyClip = (id: string) => invoke<void>("copy_clip", { id });

// --- Tray -----------------------------------------------------------------------------

export type TrayRecord = {
  id: string;
  kind: "item" | "text" | "file";
  label: string;
  itemId?: string | null;
  value?: string | null;
  isUrl: boolean;
  mime?: string | null;
  filename?: string | null;
  size?: number | null;
  lane?: string | null;
  transient: boolean;
};
export type CommitEntry = { id: string; title: string; contentType?: string };

export const trayEntries = () => invoke<TrayRecord[]>("tray_entries");
export const trayLanes = () => invoke<string[]>("tray_lanes");
export const trayAddItem = (itemId: string, label: string) => invoke<string | null>("tray_add_item", { itemId, label });
export const trayAddText = (label: string, value: string, isUrl: boolean, lane: string | null, transient = false) =>
  invoke<string>("tray_add_text", { label, value, isUrl, lane, transient });
/** Stage dropped bytes (a data: URL) as an encrypted file entry. */
export const trayAddDataUrl = (dataUrl: string, name: string, label: string, lane: string | null) =>
  invoke<string>("tray_add_data_url", { dataUrl, name, label, lane });
export const trayAddClip = (clipId: string, lane: string | null, transient = false) => invoke<string>("tray_add_clip", { clipId, lane, transient });
export const trayRemove = (ids: string[]) => invoke<void>("tray_remove", { ids });
export const trayClear = () => invoke<string[]>("tray_clear");
export const trayRestore = (ids: string[], lanes: string[] | null, entryLanes: [string, string | null][]) =>
  invoke<void>("tray_restore", { ids, lanes, entryLanes });
export const trayMove = (ids: string[], lane: string | null) => invoke<void>("tray_move", { ids, lane });
export const trayAddLane = (name: string) => invoke<void>("tray_add_lane", { name });
export const trayRenameLane = (oldName: string, newName: string) => invoke<void>("tray_rename_lane", { old: oldName, new: newName });
export const trayRemoveLane = (name: string) => invoke<void>("tray_remove_lane", { name });
export const trayDiscard = (ids: string[]) => invoke<void>("tray_discard", { ids });
/** Commit entries to the board in one transaction (all or nothing). */
export const trayCommit = (entries: CommitEntry[], environment: string, category: string) =>
  invoke<string[]>("tray_commit", { entries, environment, category });
export const trayImage = (id: string) => invoke<string>("tray_image", { id });
export const trayFileToTemp = (id: string) => invoke<string>("tray_file_to_temp", { id });
/** Delete drag-out temp files once their drag has ended. */
export const releaseDragFiles = (paths: string[]) => invoke<number>("release_drag_files", { paths });
export const stageTextFile = (label: string, value: string) => invoke<string>("stage_text_file", { label, value });

// --- Paste at cursor --------------------------------------------------------------

export const summonPasteItem = (id: string) => invoke<void>("summon_paste_item", { id });
export const summonPasteClip = (id: string) => invoke<void>("summon_paste_clip", { id });
export const trayPasteEntry = (id: string) => invoke<void>("tray_paste_entry", { id });
export const trayPasteItem = (id: string) => invoke<void>("tray_paste_item", { id });
export const trayPasteClip = (id: string) => invoke<void>("tray_paste_clip", { id });

// --- Startup, recovery key, quarantine notice ------------------------------------

/** "recovery" when the keychain lost the key but this Mac has data. */
export type StartupState = { mode: "ready" | "recovery" };
export const startupState = () => invoke<StartupState>("startup_state");
/** Tell the shell the recovery screen rendered (cancels its fallback dialog). */
export const recoveryScreenShown = () => invoke<void>("recovery_screen_shown");
/** Recovery mode only: restore the key from a code. Slow (a second or so). */
export const restoreRecoveryKey = (code: string) => invoke<void>("restore_recovery_key", { code });
export type RecoveryStatus = { created: boolean; saved: boolean; createdAt: number | null };
export const recoveryStatus = () => invoke<RecoveryStatus>("recovery_status");
/** Touch ID, then a new code (replacing any old one) to show once. */
export const createRecoveryKey = () => invoke<string>("create_recovery_key");
export const confirmRecoveryKey = () => invoke<RecoveryStatus>("confirm_recovery_key");
export type QuarantineNotice = { count: number; folder: string };
export const quarantineNotice = () => invoke<QuarantineNotice | null>("quarantine_notice");
export const dismissQuarantineNotice = () => invoke<void>("dismiss_quarantine_notice");
export const quitApp = () => invoke<void>("quit_app");
/** Restart for real (the keep-alive exit handler swallows the plugin's relaunch). */
export const restartApp = () => invoke<void>("restart_app");

// --- Backup and system ----------------------------------------------------------

export type BackupPreview = { importable: number; skipped: number };
export type BackupImport = { imported: number; duplicates: number; skipped: number };
/** Write a text backup; returns how many Items carry their value. */
export const exportBackup = (path: string, appVersion: string | null) => invoke<number>("export_backup", { path, appVersion });
export const previewBackup = (path: string) => invoke<BackupPreview>("preview_backup", { path });
export const importBackup = (path: string) => invoke<BackupImport>("import_backup", { path });
export const setAutostart = (enabled: boolean) => invoke<void>("set_autostart", { enabled });
export const getAutostart = () => invoke<boolean>("get_autostart");

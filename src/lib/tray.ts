// The "tray" — a staging shelf you fill from the ⌥Space panel, by dropping, or
// from the Clipboard lane. Holds references to board items, captured text and
// dropped files. Core owns it (encrypted; files are encrypted blobs) and every
// window renders this cache of it, refreshed by core's `tray` event.

import { coreStore } from "./core-store";
import {
  trayAddClip,
  trayAddDataUrl,
  trayAddItem,
  trayAddLane,
  trayAddText,
  trayClear,
  trayDiscard,
  trayEntries,
  trayLanes,
  trayMove,
  trayRemove,
  trayRemoveLane,
  trayRenameLane,
  trayRestore,
} from "./ipc";

export type TrayEntry = {
  id: string;
  kind: "item" | "text" | "file";
  label: string;
  itemId?: string; // kind "item" — board item reference (value fetched on paste)
  value?: string; // kind "text" — captured content
  filename?: string; // kind "file" — the staged file's name
  mime?: string; // kind "file" — dropped blob type when the OS/browser provides it
  isUrl?: boolean;
  lane?: string; // ad-hoc tray group (a "lane"); undefined = Unsorted
  transient?: boolean; // temporary commit-only entry; remove if commit is canceled
};

// entries not yet on the board (committable via the nudge / Save to board)
export function committable(entries: TrayEntry[]): TrayEntry[] {
  return entries.filter((e) => e.kind === "text" || e.kind === "file");
}

const IMG_RE = /\.(png|jpe?g|gif|webp|svg|bmp|tiff?|heic|heif|avif)$/i;
const FILE_EXT_RE = /\.[a-z0-9]{1,6}$/i;

export function isTrayImageFile(entry: Pick<TrayEntry, "kind" | "label" | "filename" | "mime">): boolean {
  return entry.kind === "file" && (!!entry.mime?.startsWith("image/") || IMG_RE.test(entry.filename ?? "") || IMG_RE.test(entry.label));
}

export function labelForTrayFile(name: string | undefined, mime?: string): string {
  const raw = (name ?? "").trim();
  const image = !!mime?.startsWith("image/") || IMG_RE.test(raw);
  if (!raw) return image ? "Image" : "File";
  if (image && /^[a-f0-9]{24,}$/i.test(raw.replace(FILE_EXT_RE, ""))) return "Image";
  return raw;
}

export const trayStore = coreStore<TrayEntry[]>(
  [],
  async () =>
    (await trayEntries()).map((e) => ({
      id: e.id,
      kind: e.kind,
      label: e.label,
      itemId: e.itemId ?? undefined,
      value: e.value ?? undefined,
      filename: e.filename ?? undefined,
      mime: e.mime ?? undefined,
      isUrl: e.isUrl,
      lane: e.lane ?? undefined,
      transient: e.transient || undefined,
    })),
  ["tray"],
);

export const lanesStore = coreStore<string[]>([], trayLanes, ["tray"]);

const reloadAll = () => {
  void trayStore.load();
  void lanesStore.load();
};

export function getTray(): TrayEntry[] {
  return trayStore.get();
}

export function useTray(): TrayEntry[] {
  return trayStore.use();
}

export function getLanes(): string[] {
  return lanesStore.get();
}

export function useLanes(): string[] {
  return lanesStore.use();
}

/** Stage a board item (`null` if it is already staged). */
export function addItemToTray(itemId: string, label: string): Promise<string | null> {
  return trayAddItem(itemId, label);
}

/** Stage text (`lane` undefined = Unsorted). */
export function addTextToTray(text: { label: string; value: string; isUrl?: boolean; lane?: string; transient?: boolean }): Promise<string> {
  return trayAddText(text.label, text.value, !!text.isUrl, text.lane ?? null, !!text.transient);
}

/** Stage dropped bytes (a data: URL) as an encrypted file. */
export function addFileToTray(dataUrl: string, name: string, label: string, lane?: string): Promise<string> {
  return trayAddDataUrl(dataUrl, name, label, lane ?? null);
}

/** Stage a Clipboard-lane clip on the Shelf (an image's bytes are copied). */
export function addClipToTray(clipId: string, transient = false): Promise<string> {
  return trayAddClip(clipId, null, transient);
}

export function removeFromTray(id: string): void {
  trayStore.set(trayStore.get().filter((e) => e.id !== id));
  void trayRemove([id]).catch(reloadAll);
}

/** Drop transient (commit-only) entries for good. */
export function discardTransient(ids: string[]): void {
  if (!ids.length) return;
  void trayDiscard(ids).catch(reloadAll);
}

export function clearTray(): void {
  trayStore.set([]);
  lanesStore.set([]); // empty tray → drop the (now pointless) lane structure too
  void trayClear().catch(reloadAll);
}

/** Undo: bring a previous snapshot of entries (and lanes) back. */
export function restoreTray(entries: TrayEntry[], laneNames?: string[]): void {
  trayStore.set(entries);
  if (laneNames) lanesStore.set(laneNames);
  void trayRestore(
    entries.map((e) => e.id),
    laneNames ?? null,
    entries.map((e) => [e.id, e.lane ?? null]),
  ).catch(reloadAll);
}

/** Move a set of entries into a lane (undefined = back to Unsorted). */
export function moveToLane(ids: Iterable<string>, lane: string | undefined): void {
  const idSet = ids instanceof Set ? ids : new Set(ids);
  trayStore.set(trayStore.get().map((e) => (idSet.has(e.id) ? { ...e, lane } : e)));
  void trayMove([...idSet], lane ?? null).catch(reloadAll);
}

export function addLane(name: string): void {
  const n = name.trim();
  if (!n) return;
  if (!getLanes().includes(n)) lanesStore.set([...getLanes(), n]);
  void trayAddLane(n).catch(reloadAll);
}

export function renameLane(oldName: string, newName: string): void {
  const nn = newName.trim();
  if (!nn || nn === oldName) return;
  const cur = getLanes();
  // merge if the target name already exists, otherwise rename in place
  lanesStore.set(cur.includes(nn) ? cur.filter((l) => l !== oldName) : cur.map((l) => (l === oldName ? nn : l)));
  trayStore.set(trayStore.get().map((e) => (e.lane === oldName ? { ...e, lane: nn } : e)));
  void trayRenameLane(oldName, nn).catch(reloadAll);
}

export function removeLane(name: string): void {
  lanesStore.set(getLanes().filter((l) => l !== name));
  // its items fall back to Unsorted — never deleted
  trayStore.set(trayStore.get().map((e) => (e.lane === name ? { ...e, lane: undefined } : e)));
  void trayRemoveLane(name).catch(reloadAll);
}

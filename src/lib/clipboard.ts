// The "Clipboard" lane — a rolling history of what you copy, separate from the
// curated Shelf. Core owns the one ring (encrypted, bounded by count and
// bytes; capture, dedupe, labels and image numbering happen there) and every
// window renders this cache of it, refreshed by core's `clips` event. A clip
// removed in one window stays removed everywhere.

import { useEffect, useState } from "react";
import { coreStore } from "./core-store";
import { clearClips, clipThumbnail, listClips, removeClips, restoreClips as restoreClipIds } from "./ipc";

export type ClipEntry = {
  id: string;
  kind: "text" | "image";
  value?: string; // kind "text"
  mime?: string; // kind "image" — e.g. "image/png"
  hasImage?: boolean; // kind "image" — full image stored (paste/stage/save/drag)
  hasThumb?: boolean; // kind "image" — small preview stored
  label: string;
  isUrl?: boolean;
  sourceApp?: string;
  ts: number; // captured-at (unix seconds)
};

export const clipsStore = coreStore<ClipEntry[]>(
  [],
  async () =>
    (await listClips()).map((c) => ({
      id: c.id,
      kind: c.kind,
      value: c.value ?? undefined,
      mime: c.mime ?? undefined,
      hasImage: c.hasImage,
      hasThumb: c.hasThumb,
      label: c.label,
      isUrl: c.isUrl,
      sourceApp: c.sourceApp ?? undefined,
      ts: Math.floor(c.capturedAt / 1000),
    })),
  ["clips"],
);

function compact(s: string): string {
  return s.replace(/\s+/g, " ").trim();
}

export function clipPreview(clip: ClipEntry): string {
  return compact(clip.value ?? clip.label);
}

export function clipMatches(clip: ClipEntry, query: string): boolean {
  const q = compact(query).toLowerCase();
  if (!q) return true;
  return [clip.label, clip.value ?? "", clip.sourceApp ?? "", clip.isUrl ? "link" : "", clip.kind].some((v) => compact(v).toLowerCase().includes(q));
}

export function filterClips(clips: ClipEntry[], query: string): ClipEntry[] {
  return clips.filter((clip) => clipMatches(clip, query));
}

export function getClipboard(): ClipEntry[] {
  return clipsStore.get();
}

export function useClipboard(): ClipEntry[] {
  return clipsStore.use();
}

export function removeClip(id: string): void {
  clipsStore.set(clipsStore.get().filter((c) => c.id !== id));
  void removeClips([id]).catch(() => void clipsStore.load());
}

/** Clear clips captured at/after `cutoffTs` (unix seconds), or all of them.
 * Returns what was removed, for Undo. */
export async function clearClipsSince(cutoffTs?: number): Promise<ClipEntry[]> {
  const cur = clipsStore.get();
  const removed = cutoffTs === undefined ? cur : cur.filter((c) => c.ts >= cutoffTs);
  clipsStore.set(cutoffTs === undefined ? [] : cur.filter((c) => c.ts < cutoffTs));
  try {
    const ids = new Set(await clearClips(cutoffTs === undefined ? null : cutoffTs * 1000));
    return removed.filter((c) => ids.has(c.id));
  } catch {
    void clipsStore.load();
    return [];
  }
}

/** Undo a removal: bring these clips back in place. */
export function restoreClips(clips: ClipEntry[]): void {
  const cur = clipsStore.get();
  const seen = new Set(cur.map((c) => c.id));
  clipsStore.set([...clips.filter((c) => !seen.has(c.id)), ...cur].sort((a, b) => b.ts - a.ts));
  void restoreClipIds(clips.map((c) => c.id)).finally(() => void clipsStore.load());
}

// Thumbnails are small encrypted blobs in core, fetched once per clip.
const thumbs = new Map<string, Promise<string | null>>();

export function useClipThumb(clip: ClipEntry): string | null {
  const [url, setUrl] = useState<string | null>(null);
  useEffect(() => {
    if (clip.kind !== "image" || !clip.hasThumb) return;
    let on = true;
    let p = thumbs.get(clip.id);
    if (!p) {
      p = clipThumbnail(clip.id).catch(() => null);
      thumbs.set(clip.id, p);
    }
    void p.then((u) => on && setUrl(u));
    return () => {
      on = false;
    };
  }, [clip.id, clip.kind, clip.hasThumb]);
  return url;
}

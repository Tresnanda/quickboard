// Personalization ("the wardrobe"): what the user dresses onto an Item, a
// Category or an Environment — tint, icon, an Item's content type, a folder
// cover. Owned by core, keyed by id, encrypted; covers are encrypted blobs
// fetched here as data URLs. This module keeps a synchronous cache the
// components render from, refreshed by core's `appearance` event.

import { useSyncExternalStore } from "react";
import { coreStore } from "./core-store";
import { getCover, listAppearance, setAppearance as saveAppearance, setCover, type AppearancePatch, type OwnerKind } from "./ipc";
import { categoryIds, environmentId, taxonomyStore } from "./taxonomy";
import type { ContentType } from "./types";
import type { TintName } from "./tints";
import type { IconName } from "./icons";

export type Appearance = {
  tint?: TintName;
  icon?: IconName;
  type?: ContentType; // explicit content type chosen at create time
  cover?: string; // folder cover image (data URL)
};

const EMPTY: Appearance = {};
type Table = Record<string, Appearance>;
const key = (kind: OwnerKind, id: string) => `${kind}:${id}`;

// Cover images by version token: a token changes whenever its cover does.
const covers = new Map<string, Promise<string | null>>();

async function fetchTable(): Promise<Table> {
  const rows = await listAppearance();
  const table: Table = {};
  await Promise.all(
    rows.map(async (r) => {
      const a: Appearance = {};
      if (r.tint) a.tint = r.tint as TintName;
      if (r.icon) a.icon = r.icon as IconName;
      if (r.contentType) a.type = r.contentType as ContentType;
      if (r.cover) {
        let p = covers.get(r.cover);
        if (!p) {
          p = getCover(r.kind, r.id).catch(() => null);
          covers.set(r.cover, p);
        }
        const url = await p;
        if (url) a.cover = url;
      }
      table[key(r.kind, r.id)] = a;
    }),
  );
  return table;
}

export const appearanceStore = coreStore<Table>({}, fetchTable, ["appearance"]);

function patchLocal(kind: OwnerKind, id: string, patch: Partial<Appearance>) {
  const k = key(kind, id);
  const next: Appearance = { ...appearanceStore.get()[k], ...patch };
  for (const f of Object.keys(next) as (keyof Appearance)[]) if (next[f] === undefined) delete next[f];
  appearanceStore.set({ ...appearanceStore.get(), [k]: next });
}

function save(kind: OwnerKind, id: string, patch: Partial<Appearance>): void {
  patchLocal(kind, id, patch);
  const wire: AppearancePatch = {};
  if ("tint" in patch) wire.tint = patch.tint ?? null;
  if ("icon" in patch) wire.icon = patch.icon ?? null;
  if ("type" in patch) wire.contentType = patch.type ?? null;
  const writes: Promise<unknown>[] = [];
  if (Object.keys(wire).length) writes.push(saveAppearance(kind, id, wire));
  if ("cover" in patch) writes.push(setCover(kind, id, patch.cover ?? null));
  void Promise.all(writes).catch(() => void appearanceStore.load());
}

// --- Items --------------------------------------------------------------------

export function getAppearance(itemId: string): Appearance {
  return appearanceStore.get()[key("item", itemId)] ?? EMPTY;
}

/** Patch an Item's appearance (`undefined` clears a field). */
export function setAppearance(itemId: string, patch: Partial<Appearance>): void {
  save("item", itemId, patch);
}

/** Subscribe a component to one item's appearance (re-renders on change). */
export function useAppearance(itemId: string): Appearance {
  return useSyncExternalStore(appearanceStore.subscribe, () => getAppearance(itemId), () => EMPTY);
}

// --- Categories (folders) and Environments, by name ------------------------------

function subscribeBoth(cb: () => void) {
  const a = appearanceStore.subscribe(cb);
  const b = taxonomyStore.subscribe(cb);
  return () => {
    a();
    b();
  };
}

/** A folder's look. Under "All environments" (`environment` null) one card
 * stands for every Category of that name; it shows the first one dressed. */
export function getCategoryAppearance(name: string, environment: string | null): Appearance {
  const table = appearanceStore.get();
  for (const id of categoryIds(name, environment)) {
    const a = table[key("category", id)];
    if (a) return a;
  }
  return EMPTY;
}

/** Dress a folder: the Category in `environment`, or under All every
 * Category of that name. */
export function setCategoryAppearance(name: string, environment: string | null, patch: Partial<Appearance>): void {
  for (const id of categoryIds(name, environment)) save("category", id, patch);
}

export function useCategoryAppearance(name: string, environment: string | null): Appearance {
  return useSyncExternalStore(subscribeBoth, () => getCategoryAppearance(name, environment), () => EMPTY);
}

export function getEnvironmentAppearance(name: string): Appearance {
  const id = environmentId(name);
  return (id && appearanceStore.get()[key("environment", id)]) || EMPTY;
}

export function setEnvironmentAppearance(name: string, patch: Partial<Appearance>): void {
  const id = environmentId(name);
  if (id) save("environment", id, patch);
}

export function useEnvironmentAppearance(name: string): Appearance {
  return useSyncExternalStore(subscribeBoth, () => getEnvironmentAppearance(name), () => EMPTY);
}

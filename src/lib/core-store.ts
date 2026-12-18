// A synchronous, React-friendly cache of one piece of core state. `get()` is
// what components render; `load()` refetches it from core; core's change
// events refetch it in every window. `set()` applies an optimistic local
// value while a write is in flight (core's event then brings the truth).

import { useSyncExternalStore } from "react";
import { onCoreEvent, type CoreEvent } from "./ipc";

export type CoreStore<T> = {
  get: () => T;
  set: (next: T) => void;
  load: () => Promise<void>;
  subscribe: (cb: () => void) => () => void;
  use: () => T;
};

const REFETCH_COALESCE_MS = 16;

export function coreStore<T>(initial: T, fetch: () => Promise<T>, events: CoreEvent[]): CoreStore<T> {
  let value = initial;
  let generation = 0;
  let listening = false;
  let timer: ReturnType<typeof setTimeout> | null = null;
  const listeners = new Set<() => void>();

  function apply(next: T) {
    value = next;
    listeners.forEach((l) => l());
  }

  // An optimistic value outranks a fetch that started before it.
  function set(next: T) {
    generation++;
    apply(next);
  }

  async function load() {
    listen();
    const g = ++generation;
    try {
      const next = await fetch();
      if (g === generation) apply(next);
    } catch {
      /* keep the last good value (e.g. outside Tauri) */
    }
  }

  // One core operation can announce several kinds at once; refetch once.
  function listen() {
    if (listening) return;
    listening = true;
    onCoreEvent(events, () => {
      if (timer) clearTimeout(timer);
      timer = setTimeout(() => {
        timer = null;
        void load();
      }, REFETCH_COALESCE_MS);
    });
  }

  function subscribe(cb: () => void) {
    listeners.add(cb);
    listen();
    return () => {
      listeners.delete(cb);
    };
  }

  const get = () => value;
  return { get, set, load, subscribe, use: () => useSyncExternalStore(subscribe, get, get) };
}

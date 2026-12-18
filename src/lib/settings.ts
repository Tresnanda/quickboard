// App preferences, owned by core (encrypted). Applied where relevant: motion
// config, density attribute, delete confirmation, reveal auto-hide, launch
// environment, clipboard history. Every window reads the same values; a
// change in one reaches the others through core's `settings` event.

import { coreStore } from "./core-store";
import { getSettings as fetchSettings, updateSettings } from "./ipc";

export type Density = "comfortable" | "compact";

export type Settings = {
  confirmDelete: boolean;
  defaultEnvironment: string | null; // null = remember last / All
  reduceMotion: boolean;
  density: Density;
  autoHideSeconds: number; // revealed secrets auto-hide after this
  lockOnBlur: boolean; // hide revealed secrets when the window loses focus
  soundEffects: boolean; // tactile UI micro-sounds (summon panel)
  clipboardHistory: boolean; // opt-in: capture copies into the tray's Clipboard lane
};

export const DEFAULT_SETTINGS: Settings = {
  confirmDelete: true,
  defaultEnvironment: null,
  reduceMotion: false,
  density: "comfortable",
  autoHideSeconds: 15,
  lockOnBlur: true,
  soundEffects: true,
  clipboardHistory: false,
};

export const settingsStore = coreStore<Settings>(DEFAULT_SETTINGS, fetchSettings, ["settings"]);

export function getSettings(): Settings {
  return settingsStore.get();
}

export function setSetting<K extends keyof Settings>(key: K, value: Settings[K]): void {
  settingsStore.set({ ...settingsStore.get(), [key]: value });
  void updateSettings({ [key]: value } as Partial<Settings>).catch(() => void settingsStore.load());
}

export function useSettings(): Settings {
  return settingsStore.use();
}

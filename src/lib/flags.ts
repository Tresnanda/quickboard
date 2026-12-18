// One-time UI flags (onboarding finished, welcome seen, Tray button found),
// owned by core so they survive into the Rune app.

import { coreStore } from "./core-store";
import { getFlags, updateFlags } from "./ipc";

export type Flags = { onboarded: boolean; welcomed: boolean; traySeen: boolean; recoveryNudged: boolean };

export const flagsStore = coreStore<Flags>({ onboarded: false, welcomed: false, traySeen: false, recoveryNudged: false }, getFlags, ["settings"]);

export function setFlag(flag: keyof Flags): void {
  flagsStore.set({ ...flagsStore.get(), [flag]: true });
  void updateFlags({ [flag]: true }).catch(() => void flagsStore.load());
}

export function useFlags(): Flags {
  return flagsStore.use();
}

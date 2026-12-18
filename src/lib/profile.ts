// The local user profile (name, avatar color, optional photo, status), owned
// by core (encrypted). Surfaced on the sidebar "you" card and editable from
// there or Settings.

import { coreStore } from "./core-store";
import { getProfile as fetchProfile, updateProfile } from "./ipc";
import type { TintName } from "./tints";

export type Profile = {
  name: string;
  tint: TintName;
  photo?: string; // data URL
  status?: string;
};

const DEFAULTS: Profile = { name: "you", tint: "violet" };

export const profileStore = coreStore<Profile>(DEFAULTS, fetchProfile, ["settings"]);

export function getProfile(): Profile {
  return profileStore.get();
}

/** Patch the profile; `undefined` photo/status values clear them. */
export function setProfile(patch: Partial<Profile>): void {
  const next = { ...profileStore.get(), ...patch };
  profileStore.set(next);
  const wire: Parameters<typeof updateProfile>[0] = {};
  if ("name" in patch && patch.name !== undefined) wire.name = patch.name;
  if ("tint" in patch && patch.tint !== undefined) wire.tint = patch.tint;
  if ("photo" in patch) wire.photo = patch.photo ?? null;
  if ("status" in patch) wire.status = patch.status ?? null;
  void updateProfile(wire).catch(() => void profileStore.load());
}

export function useProfile(): Profile {
  return profileStore.use();
}

/** First letter of the name for the avatar fallback. */
export function profileInitial(name: string): string {
  return (name.trim()[0] || "y").toUpperCase();
}

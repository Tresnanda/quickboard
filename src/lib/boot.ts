// Before a window first renders: the main window runs the one-time legacy
// import, then every window loads the core-owned state it renders from, so
// the first frame already has the user's settings, look and Tray (no flash of
// defaults). Failures fall back to defaults; core events fill in later.

import { appearanceStore } from "./appearance";
import { clipsStore } from "./clipboard";
import { flagsStore } from "./flags";
import { runLegacyImport } from "./legacy-import";
import { profileStore } from "./profile";
import { settingsStore } from "./settings";
import { taxonomyStore } from "./taxonomy";
import { lanesStore, trayStore } from "./tray";

export async function boot(window: "main" | "summon" | "tray"): Promise<void> {
  if (window === "main") await runLegacyImport();
  await Promise.all(
    [settingsStore, profileStore, flagsStore, taxonomyStore, appearanceStore, trayStore, lanesStore, clipsStore].map((s) => s.load()),
  );
}

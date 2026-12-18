// The one-time localStorage import: one call to core with every legacy key,
// keys cleared only after core confirms. Core's side (mapping, the meta
// marker, ignoring later calls) is tested in quickboard-core.

import { describe, expect, it, vi } from "vitest";
import fixture from "../../crates/quickboard-core/tests/fixtures/localstorage/export.json";
import { importLegacyStorage, LEGACY_KEYS } from "./legacy-import";

vi.mock("./ipc", () => ({ importLegacy: vi.fn() }));

function fakeStorage(init: Record<string, string>) {
  const data = new Map(Object.entries(init));
  return {
    data,
    getItem: (k: string) => data.get(k) ?? null,
    removeItem: (k: string) => void data.delete(k),
  };
}

const report = { imported: true, environments: 0, appearances: 0, trayEntries: 0, lanes: 0, clips: 0, skipped: 0 };

describe("importLegacyStorage", () => {
  it("sends every legacy key in one call, raw, and clears them after core confirms", async () => {
    const storage = fakeStorage({ qb_settings_v1: '{"density":"compact"}', qb_onboarded_v1: "1", unrelated: "keep" });
    const send = vi.fn().mockResolvedValue(report);
    expect(await importLegacyStorage(storage, send)).toBe(true);
    expect(send).toHaveBeenCalledTimes(1);
    expect(JSON.parse(send.mock.calls[0][0])).toEqual({ qb_settings_v1: '{"density":"compact"}', qb_onboarded_v1: "1" });
    expect([...storage.data.keys()]).toEqual(["unrelated"]);
  });

  it("clears nothing when core fails", async () => {
    const storage = fakeStorage({ qb_profile_v1: '{"name":"Sam"}', qb_tray_v1: "[]" });
    const send = vi.fn().mockRejectedValue("disk full");
    expect(await importLegacyStorage(storage, send)).toBe(false);
    expect(storage.data.size).toBe(2);
  });

  it("still clears when core reports the import was already done", async () => {
    const storage = fakeStorage({ qb_welcomed_v1: "1" });
    const send = vi.fn().mockResolvedValue({ ...report, imported: false });
    expect(await importLegacyStorage(storage, send)).toBe(true);
    expect(storage.data.size).toBe(0);
  });

  it("collects every key in the committed localStorage export fixture", () => {
    expect([...LEGACY_KEYS].sort()).toEqual(Object.keys(fixture).sort());
  });
});

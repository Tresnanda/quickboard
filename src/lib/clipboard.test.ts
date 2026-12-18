// Tests for clipboard.ts — the search helpers and the window-side cache of
// core's Clipboard ring. Capture, dedupe, labels, numbering and the budgets
// live in quickboard-core (crates/quickboard-core/src/tests/clips.rs).

import { beforeEach, describe, expect, it, vi } from "vitest";
import type { ClipEntry } from "./clipboard";

const ipc = vi.hoisted(() => ({
  listClips: vi.fn(),
  clearClips: vi.fn(),
  removeClips: vi.fn(() => Promise.resolve()),
  restoreClips: vi.fn(() => Promise.resolve()),
  clipThumbnail: vi.fn(() => Promise.resolve(null)),
  onCoreEvent: vi.fn(),
}));
vi.mock("./ipc", () => ipc);

async function freshModule() {
  vi.resetModules();
  return import("./clipboard");
}

beforeEach(() => {
  vi.clearAllMocks();
});

function makeClip(overrides: Partial<ClipEntry>): ClipEntry {
  return {
    id: "c" + Math.random().toString(36).slice(2),
    kind: "text",
    value: "",
    label: "",
    ts: 0,
    ...overrides,
  };
}

function wire(id: string, capturedAt: number) {
  return { id, kind: "text", label: id, value: id, isUrl: false, sourceApp: null, mime: null, capturedAt, hasImage: false, hasThumb: false };
}

describe("clipMatches", () => {
  it("returns true for an empty query", async () => {
    const { clipMatches } = await freshModule();
    expect(clipMatches(makeClip({ label: "anything" }), "")).toBe(true);
    expect(clipMatches(makeClip({ label: "anything" }), "   ")).toBe(true);
  });

  it("matches against label, value, and sourceApp (case-insensitive)", async () => {
    const { clipMatches } = await freshModule();
    const clip = makeClip({ label: "My Note", value: "some content", sourceApp: "Safari" });
    expect(clipMatches(clip, "note")).toBe(true);
    expect(clipMatches(clip, "CONTENT")).toBe(true);
    expect(clipMatches(clip, "safari")).toBe(true);
    expect(clipMatches(clip, "nomatch")).toBe(false);
  });

  it("matches the 'link' token when isUrl is set", async () => {
    const { clipMatches } = await freshModule();
    expect(clipMatches(makeClip({ isUrl: true }), "link")).toBe(true);
    expect(clipMatches(makeClip({ isUrl: false }), "link")).toBe(false);
  });
});

describe("filterClips", () => {
  it("keeps only matching clips", async () => {
    const { filterClips } = await freshModule();
    const clips = [
      makeClip({ label: "alpha" }),
      makeClip({ label: "beta" }),
      makeClip({ label: "alphabet" }),
    ];
    expect(filterClips(clips, "alpha").map((c) => c.label)).toEqual(["alpha", "alphabet"]);
  });
});

describe("clipsStore", () => {
  it("maps core clips (ms) to entries (seconds)", async () => {
    ipc.listClips.mockResolvedValue([wire("a", 5_000), wire("b", 2_500)]);
    const { clipsStore, getClipboard } = await freshModule();
    await clipsStore.load();
    expect(getClipboard().map((c) => [c.id, c.ts])).toEqual([
      ["a", 5],
      ["b", 2],
    ]);
  });

  it("clearClipsSince sends the cutoff in ms and returns what core removed", async () => {
    ipc.listClips.mockResolvedValue([wire("new", 9_000), wire("old", 1_000)]);
    ipc.clearClips.mockResolvedValue(["new"]);
    const { clipsStore, clearClipsSince, getClipboard } = await freshModule();
    await clipsStore.load();
    const removed = await clearClipsSince(5);
    expect(ipc.clearClips).toHaveBeenCalledWith(5_000);
    expect(removed.map((c) => c.id)).toEqual(["new"]);
    expect(getClipboard().map((c) => c.id)).toEqual(["old"]);
  });

  it("clearClipsSince() with no cutoff clears everything", async () => {
    ipc.listClips.mockResolvedValue([wire("a", 2_000), wire("b", 1_000)]);
    ipc.clearClips.mockResolvedValue(["a", "b"]);
    const { clipsStore, clearClipsSince, getClipboard } = await freshModule();
    await clipsStore.load();
    expect((await clearClipsSince()).length).toBe(2);
    expect(ipc.clearClips).toHaveBeenCalledWith(null);
    expect(getClipboard()).toEqual([]);
  });

  it("restoreClips puts entries back newest-first and asks core to restore them", async () => {
    ipc.listClips.mockResolvedValue([wire("b", 2_000)]);
    const { clipsStore, getClipboard, restoreClips } = await freshModule();
    await clipsStore.load();
    restoreClips([makeClip({ id: "a", ts: 3 }), makeClip({ id: "c", ts: 1 })]);
    expect(getClipboard().map((c) => c.id)).toEqual(["a", "b", "c"]);
    expect(ipc.restoreClips).toHaveBeenCalledWith(["a", "c"]);
  });

  it("removeClip drops it locally and in core", async () => {
    ipc.listClips.mockResolvedValue([wire("a", 2_000), wire("b", 1_000)]);
    const { clipsStore, getClipboard, removeClip } = await freshModule();
    await clipsStore.load();
    removeClip("a");
    expect(getClipboard().map((c) => c.id)).toEqual(["b"]);
    expect(ipc.removeClips).toHaveBeenCalledWith(["a"]);
  });
});

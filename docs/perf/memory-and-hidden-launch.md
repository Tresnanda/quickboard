# Memory and the hidden launch (2026-12-19)

The first Mac QA of the Rune dogfood build, on a copy of the owner's data (51 Items, 7 folders,
34 Tray entries in 4 lanes, 100 clips), found two problems:

- Launching with `--hidden` (every login launch) kept one core at ~99% until the board opened.
- With the board open the app used 418–522 MB (peak 692 MB), against 267 MB for the Tauri app's
  six processes. Only ~71 MB of it was live.

## The dataset

`QUICKBOARD_DEMO=heavy` seeds a dataset of that size ([`demo::heavy`](../../crates/quickboard-app/src/demo/heavy.rs)):
51 Items in 7 folders, 12 of them 3–4 MP screenshots (PNG) and photos (JPEG); a cover photo on
every folder and a profile photo; 100 clips, 20 of them 2 MP screenshots; and 34 Tray entries in
4 lanes, 20 of them images. The pictures are drawn in code at the sizes and compression of real
screenshots and photos. `QUICKBOARD_DEMO_DIR` keeps the seeded folder between runs (seeding
takes a while), and `QUICKBOARD_DEMO_CYCLE=10,40,55` opens the board at 10 s, closes it at 40 s
and opens it again at 55 s, so a run needs no menu-bar icon to click. Release builds take
`--demo` only with the `perf-demo` feature, which never ships:

```sh
cargo build -p quickboard-app --release --features perf-demo
QUICKBOARD_DEMO=heavy QUICKBOARD_DEMO_DIR=~/dev/tmp/qb-heavy target/release/quickboard --demo
docs/perf/tools/cycle.sh target/release/quickboard after ~/dev/tmp/qb-heavy   # Linux
```

## Linux numbers (fedora, X11 in screen-relay, llvmpipe, release build)

`docs/perf/tools/cycle.sh`, two runs each (RSS):

| | before | after |
|---|---|---|
| hidden launch, settled | 225–230 MB (129 MB anonymous) | 130–149 MB |
| board open: peak / settled | 405–426 / 376–381 MB | 237–250 / 230–243 MB |
| board closed | 377–431 MB | 233–242 MB |
| board reopened | 376–381 MB | 210–230 MB |
| GPU memory (llvmpipe's `memfd`), board open | 68 MB | 7 MB |
| anonymous memory, board open | 193–198 MB | 109–119 MB |
| CPU, hidden and idle | 0% | 0% |

The rest of Linux's RSS is mostly not on a Mac: llvmpipe's LLVM (~48 MB of a shared library), the
mapped binary (~40 MB) and Rune's own heap, which the small demo also uses (103 MB anonymous with
the board open on the reference demo, before any change).

## What used the memory

1. **Covers decoded whole.** A folder's cover photo, the profile photo and an Item's photo
   decoded at full size with `ImageCache::load`, mips and all, and stayed resident and on the GPU:
   seven 1600 × 1000 covers drawn on 178 × 132 pt cards were ~60 MB of textures. They now decode to
   the size they're drawn at (`load_resized`; `board::covers`): 356 × 264 px for a card, at most
   1440 px wide for the detail card's full-photo preview, which now reads the photo's own size
   (`Image::intrinsic_size`).
2. **Every picture at once.** Each thumbnail and cover started its own task, and Rune's task pool
   starts a thread whenever none is idle, so launch read and decrypted ~40 pictures on ~40 threads
   while Rune decoded them in parallel (a PNG decodes whole before it's scaled down: 16 MB for a
   4 MP screenshot). The allocator kept what that burst touched. Now one queue
   (`images::ImageQueue`) reads and decodes one picture at a time, waiting for each decode.
3. **Freed memory not given back with no window.** Rune trims the heap when a window rests; a
   hidden launch decodes every thumbnail with no window to rest. Once the queue has been quiet
   for 0.5 s, the app gives the freed memory back itself (`malloc_trim(0)` with glibc,
   `malloc_zone_pressure_relief(NULL, 0)` on macOS, as Rune does at rest).

No allocator was added.

## The hidden-launch CPU spin

It doesn't reproduce on X11: a hidden launch idled at 0% before the change too. The fix is
platform-independent: a hidden launch now makes the board `App::windowless()`, so there is no
native board window, surface or display link until `AppHandle::open` creates it, shown and
focused. What used to run in `on_ready` (the update handoff's ready signal, hiding the Dock icon,
the menu-bar icon) runs from an update queued before `run`, which Rune drains on the main thread
as the event loop starts (`Resumed`), before any frame. Core, Summon, the Tray, the hotkeys and
`poll` don't depend on the board's window (`setup` runs when the runtime is built).

The cause wasn't confirmed: it needs the Mac. The likeliest candidate is in
`rune-host/src/window/host/any_host/turn.rs`: `about_to_wait_in_turn` asks the primary window
to redraw whenever another window changed the shared state (`sync_shared_state`) or the font
families moved (`follow_font_families`, which stays true while the text epoch is behind). It checks
only that a native window exists, not that it's shown. On macOS a redraw requested in
`AboutToWait` wakes the loop again at once, and a never-shown window (`Life::Unopened`) skips the
paint as covered, so nothing clears the condition. The Summon panel, which is a launcher only on macOS and keeps
rendering its cached frame while hidden, is one way the shared state keeps moving. A window shown
and then hidden (`Life::Hidden`) takes another path, which fits the report that showing the board
and hiding it in `on_ready` idled at 0%. With no native window, that branch never runs.

## For the Mac agent to re-measure

On the owner's real data, signed dogfood build:

1. **Hidden-launch CPU:** `quickboard --hidden`, then `top -pid <pid> -stats pid,cpu,threads`
   for a minute: 0% once core has opened and thumbnails have decoded.
2. **No flash, no focus steal at login:** log out and in with Open at Login on. The board and the
   Dock icon must not appear, and the front app must keep focus. Then open the board from the menu
   bar: it appears focused, with the Dock icon.
3. **Lifecycle unchanged:** red close keeps the Dock icon; ⌘Q hides the board and the Dock icon;
   reopening from Finder shows the board; the menu's Quit quits; Summon and the Tray work from a
   hidden launch before the board was ever opened.
4. **Physical footprint vs Tauri:** `footprint -p <pid>` (or Activity Monitor's Memory column)
   with the board open and settled, after a hidden launch → open → close → reopen, and the peak
   (`footprint -p <pid> --sample 0.5` through launch). Target: clearly under Tauri's 267 MB,
   ideally under 150 MB, with the peak close to steady state.
5. **The macOS heap release:** `images::release_free_memory` calls
   `malloc_zone_pressure_relief`, which Linux can't compile or run.

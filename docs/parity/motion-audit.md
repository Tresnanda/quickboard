# Motion parity audit: catalog vs Rune app

Every id in `reference/m0/motion-catalog.md` (327) against `crates/quickboard-app/src`, twice: **before** the motion pass (43d5ef6) and **after** it (this branch). Presets come from `crates/quickboard-theme/src/motion/sites/*.rs`. Paths are relative to `crates/quickboard-app/src/` unless they start with `crates/`. Numbers, videos and the method for the clips are in [motion-pass.md](motion-pass.md).

**Classes.** `a` ported faithfully; `b` approximated; `c` missing; `d` coded, but the commit that triggers it lands in one frame; `n/a` no motion of its own. A combined class (`a/d`) is per part or per trigger path, explained in the row.

**How the `d` rows were judged (before).** From the code, then confirmed on the onboarding, Summon and Tray clips (`motion-pass/tools/capture.sh`): a `d` commit shows as a one-frame change, `t90` 0 ms.
- A commit no input in the window caused lands at once unless its Tx calls `tx.animated()`, and `tx.animated()` only reaches the **main** window's commit. Summon and Tray get every non-input commit (hotkey, app poll, `tray_task`/`spawn_core` results, `core_link` refresh, a change made in another window) instantly. Only one-shot `Sequence`s keyed per open, or state mutated in the tap's own commit, get around this.
- Marked animated before the pass: `core_link` change events (main window), `spawn_core` results (main), `tray_task` results (main only), `board_poll` when `board_timers` changed, `tray_poll` when it changed (main only), `tray_close`, `open_commit`.
- Not marked: `m6_poll` (`settings_poll`, `onboarding_poll`, `recovery_poll`), `summon_poll`, `core_link::connect`'s first `core_ready`, `toggle_summon`/`show_summon`, `show_tray`, Settings/updater task results, thumbnail and cover decode wakes. The app poll shares one Tx, so a poll commit is animated by accident when the Tray or board half of the same poll also changed.
- Rune also makes some *input* commits instant: typing in a text field and focusing a field on pointer-down (`Tx::instant` docs, rune-el `tx.rs:658`). A few rows file these under `d` (SUM-22/23, BRD-33's search, ONB-14/15) and say "typing".

**What fixed the `d`s (after).** `motion::Cause` records which windows (main, Summon, Tray) should animate their next commit; each window's own poll (`SharedWindowSpec::poll`, added for Summon and the Tray in `app.rs`) takes its cause and calls `tx.animated()`, which then merges into that window's frame commit. Core events ask every window; hotkeys, flashes, Tray task results and Tray taps that change the main window ask the window that shows the change. Settings' and onboarding's polls and the remaining task landings call `tx.animated()` directly. Elements a typing commit mounts animate with one-shot sequences, which play on mount whatever the commit.

**Clamps checked.** Presence blur is capped at 4 px, and a transition that travels drops its blur entirely. Scale is clamped to [0.9, 1.1], or a 0.5 floor with `allow_small_scale()`. `Sequence`/`Beat` keyframes and property motion (`.blur().blur_motion()`, `.scale().scale_motion()`) aren't: the pass moves clamped transitions to those.

## SUM: Summon panel

| ID | title | before | after | before: evidence | after: what changed or still differs | code location |
|---|---|---|---|---|---|---|
| SUM-01 | Window geometry, level and chrome | n/a | n/a | static; launcher panel, floating level, no shadow, 620 card inset 40 |  | crates/quickboard-app/src/app.rs:212 |
| SUM-02 | Show: position on cursor's screen, order front, become key | n/a | n/a | native; one-frame show, placed upper third of pointer display |  | crates/quickboard-app/src/state.rs:367 |
| SUM-03 | Hide paths (all instant) | n/a | n/a | native; `hide_summon` orders out in one frame on every path |  | crates/quickboard-app/src/state.rs:382 |
| SUM-04 | Paste-at-cursor settle (140ms floor) | n/a | n/a | behaviour; `paste_after_copy` waits for the previous app, then ⌘V |  | crates/quickboard-app/src/state.rs:481 |
| SUM-05 | Focus handling | n/a | n/a | behaviour; query `focused` on reset, `keep_caret` on clicks |  | crates/quickboard-app/src/summon/mod.rs:107 |
| SUM-06 | Card entrance (replayed on every summon) | a | a | one-shot `Sequence` (opacity 0, scale .985, y −4, 0.13 s ease-out) on a card remounted by `summon_poll` one frame after the reveal; workaround for the settling show commit |  | crates/quickboard-app/src/summon/view.rs:88 |
| SUM-07 | Card surface (static) | n/a | n/a | static |  | crates/quickboard-app/src/summon/view.rs:55 |
| SUM-08 | Search row (static states) | n/a | n/a | static |  | crates/quickboard-app/src/summon/view.rs:157 |
| SUM-09 | Chip group swap (root ↔ environment drill-in) | a | a | offset ±8 + fade, exit then `enter_delay(exit)` = mode wait; chip `on_press` is input. Hold 150 ms vs ref 183 ms; auto-reset on a vanished env (`summon_fix_scope`, core refresh) lands at once |  | crates/quickboard-app/src/summon/view.rs:218 |
| SUM-10 | Active chip pill glide (layoutId scope-pill) | a | a | `matched` per generation+row, SUM-10 spring (canonical PILL by design); label colour instant. Ref's late "All" pill step across a drill not reproduced |  | crates/quickboard-app/src/summon/view.rs:313 |
| SUM-11 | Chip press | a | a | `press_scale(0.93)` on SUM-11 curve; none under reduce |  | crates/quickboard-app/src/summon/view.rs:305 |
| SUM-12 | Chip hover | n/a | n/a | instant; `group_color` ink with `hover_motion_within(INSTANT)` |  | crates/quickboard-app/src/summon/view.rs:339 |
| SUM-13 | Environment back button press | a | a | `press_scale(0.93)` on SUM-13 curve |  | crates/quickboard-app/src/summon/view.rs:382 |
| SUM-14 | Section label / "Recent copies" divider | n/a | n/a | instant; label text swap, sub-label inside `instant_changes` list |  | crates/quickboard-app/src/summon/view.rs:391 |
| SUM-15 | Selection cursor glide (layoutId sel-bg) | a | a | `matched` in place, SEL spring 1100/60/0.5 (parity t100 matches); key/hover are input. Idx reset by typing lands at once (Rune makes text edits instant) |  | crates/quickboard-app/src/summon/view.rs:450 |
| SUM-16 | Active row icon pop (board items only) | a | a | tile `scale(1.08)` + `scale_motion(POP)` + `animated_changes`; clip tiles don't scale, as ref |  | crates/quickboard-app/src/summon/view.rs:571 |
| SUM-17 | Active row hint slide-in | a | a | offset(8,0)+fade on SUM-17 spring, symmetric exit; no blur so no clamp |  | crates/quickboard-app/src/summon/view.rs:467 |
| SUM-18 | Hover-to-select gating | n/a | n/a | behaviour; `pointer_at` calibrates first move, `summon_hover` gated |  | crates/quickboard-app/src/summon/mod.rs:136 |
| SUM-19 | Keyboard navigation and scroll-into-view | n/a | n/a | behaviour; wrap/clamp keys + `tx.scroll_into_view` (Rune reveal curve not checked vs instant scroll) |  | crates/quickboard-app/src/summon/mod.rs:297 |
| SUM-20 | List content changes (no row animation) | n/a | n/a | instant; `list.instant_changes()` |  | crates/quickboard-app/src/summon/view.rs:429 |
| SUM-21 | Row cursors | n/a | n/a | static; no motion (pointer/grab cursors not set either) |  | crates/quickboard-app/src/summon/view.rs:511 |
| SUM-22 | Empty-state / "Save to board" button entrance | d | a | offset(0,6)+fade coded, but its trigger is typing a non-matching query: Rune makes text-edit commits `instant` automatically (`on_edit`/`summon_query_changed` has no Tx), so the button mounts at once | a one-shot rise sequence (opacity, y 6) plays on mount, so the typing commit no longer lands it at once | crates/quickboard-app/src/summon/view.rs:748 |
| SUM-23 | Save button states and press | c/a | c/a | bg+shadow on canSave flip: no colour/shadow motion and the typing commit is instant → snaps (c); press 0.985 on SUM-23 part 2 (a) | unchanged: the fill and shadow still snap on the typing commit | crates/quickboard-app/src/summon/view.rs:760 |
| SUM-24 | Footer hints ↔ flash message swap | a/d | a | swap + mode-wait delays coded; plays only for flashes raised in an input commit (Tab stage, non-image file Enter). ⌘C `summon_copy`, ⌘↵ `summon_save_value`, unlock-fail and image-fallback flashes are set in task `handle.update` (no animated, can't reach Summon) → instant; every flash exit/hints return is `summon_poll` → instant | flashes and their clear ask Summon for a cause (`motion::Cause`), so every flash path swaps on its curves | crates/quickboard-app/src/summon/mod.rs:394 |
| SUM-25 | Flash check badge pop | b/d | a | `Transition::scale(0.5).allow_small_scale()`: floors at 0.5 (ref 0→1), no −30° rotate; spring+50 ms delay kept. Same task-result paths as SUM-24 land at once | keyframes from scale 0 and −30° on the baked spring (`motion::pop_beats`), 50 ms delay; every flash path animates | crates/quickboard-app/src/summon/view.rs:828 |
| SUM-26 | Flash messages and when they fire | n/a | n/a | behaviour; 1.5 s, texts word for word, each message gets full time |  | crates/quickboard-app/src/summon/mod.rs:18 |
| SUM-27 | Drop overlay fade + backdrop blur | c | c | Summon has no `on_drop_files`/overlay; file drop into the panel not ported | unchanged: Summon has no file drop (a missing feature, not motion) | crates/quickboard-app/src/summon/view.rs (absent) |
| SUM-28 | Drop overlay icon pop | c | c | no drop overlay | unchanged: no drop overlay | crates/quickboard-app/src/summon/view.rs (absent) |
| SUM-29 | Row ghost dim while grabbing | c | c | Summon rows have no `drag_out`; no ghost dim | unchanged: no drag-out from Summon rows | crates/quickboard-app/src/summon/view.rs:511 |
| SUM-30 | Thumbnail recoil on grab | c | c | no drag-out, no recoil keyframes | unchanged: no drag-out from Summon rows | crates/quickboard-app/src/summon/view.rs:571 |
| SUM-31 | Native drag image lift-off and dismiss on drop | c | c | native drag-out from Summon file rows not ported (hint still says "drag out") | unchanged: no drag-out from Summon rows | crates/quickboard-app/src/summon/view.rs:602 |
| SUM-32 | Enter on a text board item (paste, Touch ID aware) | n/a | n/a | behaviour; `summon_paste_item`, cancel hides, failure flashes |  | crates/quickboard-app/src/summon/mod.rs:458 |
| SUM-33 | Enter on a clip row | n/a | n/a | behaviour; `summon_paste_clip` |  | crates/quickboard-app/src/summon/mod.rs:496 |
| SUM-34 | Enter on an image file item | n/a | n/a | behaviour; failure → stage to Tray |  | crates/quickboard-app/src/summon/mod.rs:475 |
| SUM-35 | Enter on a non-image file item | n/a | n/a | behaviour; `summon_stage_item` + `show_tray_behind_summon` |  | crates/quickboard-app/src/summon/mod.rs:443 |
| SUM-36 | ⌘C copy highlighted | n/a | n/a | behaviour; `summon_copy` (its flash: see SUM-24 d) |  | crates/quickboard-app/src/summon/mod.rs:532 |
| SUM-37 | ⌘↵ save typed text / save clip | n/a | n/a | behaviour; `summon_save_value` (flash: SUM-24 d) |  | crates/quickboard-app/src/summon/mod.rs:591 |
| SUM-38 | Tab: stage to tray | n/a | n/a | behaviour; flash set in the key's commit, so it animates |  | crates/quickboard-app/src/summon/mod.rs:648 |
| SUM-39 | sfx.open | n/a | n/a | sound; not ported (no sound player) |  | — |
| SUM-40 | sfx.move | n/a | n/a | sound; not ported |  | — |
| SUM-41 | sfx.paste | n/a | n/a | sound; not ported |  | — |
| SUM-42 | sfx.save | n/a | n/a | sound; not ported |  | — |
| SUM-43 | CopyCheck icon cross-fade | c | a | row/detail swap `Icon::Copy`↔`Icon::Check` in place on the same element; no scale/fade/blur crossfade (would also clamp blur 4 ok, scale .25→.5) | `rows::copy_check`: the glyphs cross in one box, scale .25 (allow_small_scale), fade, blur 4 on BRD-48 | crates/quickboard-app/src/board/rows.rs:303 |
| SUM-44 | useCopy timing (board copy feedback) | n/a | n/a | behaviour; `COPIED_SECONDS` 1.2 + green toast |  | crates/quickboard-app/src/board/actions.rs:124 |
| SUM-45 | useReveal timing (in-place secret reveal) | n/a | n/a | behaviour; detail `reveal_timer` |  | crates/quickboard-app/src/board/mod.rs:672 |
| SUM-46 | Failed-unlock fingerprint shake | c | a | rose toast shows a static `Icon::Fingerprint`; no x-shake sequence | the fingerprint shakes x 0, −2.5, 2.5, −2, 2, 0 over 0.4 s; still under Reduce Motion | crates/quickboard-app/src/board/actions.rs:146 |
| SUM-47 | usePreview (masked value preview) | n/a | n/a | instant |  | — |
| SUM-48 | Input assist off | n/a | n/a | behaviour; `.spellcheck(false).autocorrect(false)` on the query |  | crates/quickboard-app/src/summon/view.rs:170 |

## CMD: Command palette (main window)

| ID | title | before | after | before: evidence | after: what changed or still differs | code location |
|---|---|---|---|---|---|---|
| CMD-01 | Open / close (instant) | b | a | `ModalSpec.instant: true` only skips setting transitions, so scrim and layer keep Rune's default `Transition::opacity()` (0.3 s in / 0.24 s out) on ⌘K, Esc, click and copy-close (spawn_core is `animated`); ref is one frame | `ModalSpec.instant` now sets `Transition::none()` on scrim and layer | crates/quickboard-app/src/ui/modal.rs:124 |
| CMD-02 | Palette surface (static) | n/a | n/a | static |  | crates/quickboard-app/src/board/palette.rs:167 |
| CMD-03 | Focus on open | n/a | n/a | behaviour; `focus_when_shown("palette-query")` |  | crates/quickboard-app/src/board/mod.rs:479 |
| CMD-04 | Row highlight (hover + arrows) | n/a | n/a | instant; active fill set per row, no motion asked |  | crates/quickboard-app/src/board/palette.rs:158 |
| CMD-05 | "↵ copy" hint | b | a | hint text mounts on the active row with no `Transition::none()`, so hover/arrow commits give it Rune's default 0.3 s fade in / 0.24 s out; ref instant | the hint carries `Transition::none()` | crates/quickboard-app/src/board/palette.rs:159 |
| CMD-06 | Enter: copy flow and failure toast | n/a | n/a | behaviour; copy via `copy_item(Palette)`, closes; failure rose toast (shake missing, see SUM-46) |  | crates/quickboard-app/src/board/palette.rs:211 |
| CMD-07 | Empty state | n/a | n/a | instant; "No matches" mounts in typing commits, which Rune makes instant |  | crates/quickboard-app/src/board/palette.rs:96 |

## TRY: Tray (+ nudge)

Paths are under `crates/quickboard-app/src/`.

| ID | title | before | after | before: evidence | after: what changed or still differs | code location |
|---|---|---|---|---|---|---|
| TRY-01 | Tray window shell | n/a | n/a | static: borderless transparent floating non-activating panel, card inset 20 |  | app.rs:220 (`tray_options`), tray/view.rs:53 |
| TRY-02 | Show + position (`show_tray`) | n/a | n/a | native: placed top-right of pointer screen and shown in one frame |  | state.rs:399, placement.rs:54 |
| TRY-03 | Toggle hotkey ⌥⇧Space | n/a | n/a | behaviour: `toggle_tray` → `tray_close` (TRY-08) or `show_tray` (TRY-07) |  | state.rs:388 |
| TRY-04 | Hide paths (instant vs animated) | n/a | n/a | behaviour: `tray_hide_now` (commit, image paste) orders out at once; next show still animates (fixes Surprise 1) |  | tray/mod.rs:595 |
| TRY-05 | Focus / click-outside / keyboard | n/a | n/a | behaviour: no blur hide; differs only in that Esc closes (`tray_key`) and the panel takes key on show |  | tray/mod.rs:714 |
| TRY-06 | Header drag region | n/a | n/a | native: `.window_drag_only()` on the header row |  | tray/view.rs:248 |
| TRY-07 | Panel entrance | a | a | hotkey/poll can't animate the Tray, so a remounted one-shot `Sequence` keyed `tray-pose-{gen}-open` plays baked 440/30 (or PANEL) on opacity/scale .9/y −10, origin top-right; under Reduce Motion the sequence lands at once (TS still faded opacity) |  | tray/view.rs:80, tray/view.rs:148, tray/mod.rs:601 |
| TRY-08 | Panel exit + delayed window hide | a | a | `tray_close` → `Stage::Closing`, close `Sequence` keyed per close to .9/−10/0; `tray_poll` hides after `HIDE_AFTER` |  | tray/mod.rs:579, tray/view.rs:148 |
| TRY-09 | Drop overlay fade | a | a | opacity `Transition` on the TRY-09 curve, flipped by `on_drop_hover` / drop (window drag events); backdrop blur kept |  | tray/view.rs:1962 |
| TRY-10 | Drop overlay icon pop | a | a | `Sequence` scale .85→1.08→1, y 5→1→0, cubic(.34,1.4,.5,1) per segment (y mid-beat approximates the overshoot) |  | tray/view.rs:2011 |
| TRY-11 | Drop landing sequence | d | a | `tray_drop_files` stages via `tray_task`; its result commit (`handle.update`, tx.animated reaches only the main window) does `tray_show_view(Shelf)`, and the new rows come from the `core_link` refresh, so the mode/tab crossfade and row enter land in one frame (text drops switch view in the drop's own commit, rows still instant) | the drop task result asks the Tray for a cause | tray/mod.rs:1205, tray/mod.rs:1235, tray/mod.rs:1298, core_link.rs:64 |
| TRY-12 | Notice enter / exit | a | a | enter offset(0,10)+scale .96+opacity on TRY-12 curve, raised in the tap's commit; exit is a delayed per-notice `Sequence` (y 8, scale .97, 0) because the poll can't animate; failure notices raised in `tray_task` results (`STAGE_IMAGE_FAILED`) enter instantly |  | ui/notice.rs:24, tray/mod.rs:1274 |
| TRY-13 | Notice auto-dismiss / replacement | b | b | 3.2 s timer kept (sequence delay + `tray_poll`), but each notice gets a new wrapper key `tray-notice-life-{id}` (with `Transition::none`), so a replacement ("Removed" → "Restored") makes the old pill vanish and the new one re-enter instead of swapping text in place | unchanged | ui/notice.rs:26, tray/mod.rs:627 |
| TRY-14 | Notice action button | a | a | Undo `hover_fill` + `hover_motion` on TRY-14 (CSS 150 / HOVER) |  | ui/notice.rs:64 |
| TRY-15 | View-switch pill slide | a | a | `matched("tray-tab-pill-{gen}")` + `matched_motion(TRY-15)` glides on tab press; generation stops glides across opens |  | tray/view.rs:273 |
| TRY-16 | Tab label colour + count badge | a | a | label colour rides the tab's `.motion(TRY-16)` spring (child text/icon colour following it unverified); badge mounts/changes instantly as TS |  | tray/view.rs:254 |
| TRY-17 | Select-all button pop in/out | a | a | `Transition::scale(0.6).allow_small_scale()+opacity` on 600/22 (POP), scale within the 0.5 floor |  | tray/view.rs:315 |
| TRY-18 | Select-all press + active colour | a/b | a/b | press 0.9 on TRY-18/0 (a); hover uses TRY-41's curve, but the active ink fill / white icon swap has no site curve (TRY-18/1 unused, element default) | unchanged | tray/view.rs:330, tray/view.rs:356 |
| TRY-19 | Close button | a | a | hover fill on TRY-41 (same CSS 150), icon `group_color`, press 0.88 on TRY-19/1 |  | tray/view.rs:359 |
| TRY-20 | Board controls bar mount | a | a | enter offset(0,−6)+opacity on TRY-20 curve, exit `Transition::none` (instant, as TS) |  | tray/view.rs:380 |
| TRY-21 | Lane bar mount | a | a | same recipe on TRY-21; when the first entry arrives by drop/capture the mount is a non-input commit and lands at once (rare) |  | tray/view.rs:380 |
| TRY-22 | Clipboard search/filter bar mount | a | a | same recipe on TRY-22 (0.18 s); first-clip capture while on Clipboard mounts it with no motion (poll/`core_link`) |  | tray/view.rs:380 |
| TRY-23 | Clipboard search input | n/a | n/a | static: field with no focus ring |  | tray/view.rs:659 |
| TRY-24 | Mode crossfade (Board ↔ Shelf/Clipboard) | b | b | `Transition::blur(7.0)+opacity` with `enter_delay` = exit (wait mode kept), but presence blur clamps to 4 px (TS 7 px); the drop-landing switch lands at once (TRY-11) | unchanged: the presence blur is still capped at 4 pt (TS 7) | tray/view.rs:847 |
| TRY-25 | Tab crossfade (Shelf ↔ Clipboard) | b | b | `Transition::blur(6.0)+opacity`, wait via `enter_delay`; blur clamped to 4 px (TS 6 px) | unchanged: blur capped at 4 pt (TS 6) | tray/view.rs:833 |
| TRY-26 | Row enter | a/b/d | a/b | a: offset(0,8)+scale .97+opacity on row spring for tap-caused adds (Undo, Stage); b: lane switch sets `swap`, so rows brought in by a lane change mount instantly (TS animates them, its list container persists); d: rows from file/text drop, Summon ⇥ staging (`toggle`/`core_link`), clipboard capture arrive in non-input commits and land at once | d fixed (Tray causes); rows a lane change brings in still mount without the enter | tray/view.rs:1031, tray/mod.rs:745, core_link.rs:64 |
| TRY-27 | Row exit | a | a | scale .94+opacity exit on TRY-27; remove/move/clear mutate `board.tray` in the tap's commit so exits play; removals from other windows land at once (Tray usually hidden then) |  | tray/view.rs:1031, tray/mod.rs:889 |
| TRY-28 | Row layout reflow | a/d | a | rows container `.motion(TRY-28 spring)` reflows on tap commits (a); reflow caused by drop/capture/`core_link` rows is instant (d) | reflows from drops, captures and core refreshes animate (Tray causes) | tray/view.rs:921 |
| TRY-29 | Row hover / selected background | a | a | `hover_fill` + `hover_motion(TRY-29)`; selected fill without hover, as TS |  | tray/view.rs:1216 |
| TRY-30 | Row press | a | a | `press_site(0.985, TRY-30)` on pasteable rows only |  | tray/view.rs:1395 |
| TRY-31 | Row cursor + tooltip hint | n/a | n/a | behaviour: cursor + `help` with 1 s delay |  | tray/view.rs:1139 |
| TRY-32 | Selection checkbox reveal | a | a | `group_opacity(0,1)` + `group_motion(TRY-32)` on row hover; always shown when selected/any/lanes |  | tray/view.rs:1257 |
| TRY-33 | Checkbox fill + check glyph pop | a/b | a | box fill rides `.motion(TRY-33/0)` (a); glyph `Transition::scale(0.5).allow_small_scale()` starts at 0.5, TS 0.3 (floor), on 600/24 (b) | the check glyph pops from .3 as keyframes on the baked 600/24 spring | tray/view.rs:1231 |
| TRY-34 | Icon/thumbnail tile hover scale | a | a | `hover_scale(1.08)` + `hover_motion(TRY-34)` 400/18; off under reduced |  | tray/view.rs:1277 |
| TRY-35 | Thumbnail fade-in | d | d | opacity `Transition` on TRY-35, but the thumb lands from a decode task (`TrayThumbs::refresh` → `handle.update(… loaded)` / image-cache waker), a non-input commit, so it pops in | unchanged: thumbnails land from the decode task (perf agent's area) | tray/view.rs:1290, tray/thumbs.rs:93 |
| TRY-36 | Paste success flash overlay | b | b | plays despite arriving in the paste task's commit (keyed `flash-{seq}` `Sequence`), but scale .96→1 completes at the 0.45 s mid-beat instead of over the full 0.9 s | unchanged | tray/view.rs:1044, tray/view.rs:1057 |
| TRY-37 | Paste success check badge swap | d/b | a | `tray_flash` runs in the `tray_paste` task result (`handle.update`, no input in the Tray) and the flash clears in `tray_poll`, so the actions fade-out, the badge enter and its exit are Transitions that land in one frame; also badge scale from 0.5 (TS 0.4), no −25° rotate, exit to 0.5 (TS 0.6) | the badge pops from .4 and −25° (keyframes); the actions fade out first; paste results ask the Tray | tray/view.rs:1334, tray/mod.rs:1048, tray/mod.rs:1102, tray/mod.rs:649 |
| TRY-38 | Row action buttons | a | a | actions span opacity Transition (always visible, matching TS in practice), instant hover fill, press 0.85 on TRY-38/2 |  | tray/view.rs:1151, tray/view.rs:1355 |
| TRY-39 | Paste sequence timing | n/a | n/a | behaviour: `busy` gate, copy off-thread, flash after the copy, paste-when-frontmost; sound not ported (TRY-69) |  | tray/mod.rs:1014 |
| TRY-40 | Lane chip press + sliding active pill | a | a | press 0.93 on TRY-40/0; ink pill `matched("tray-lane-pill-{gen}")` with TRY-40/1 spring, in the tap's commit (list refilter: see TRY-26 b) |  | tray/view.rs:501 |
| TRY-41 | Lane chip inactive hover / text colour | a | a | `hover_fill_at(CHIP_HOVER, TRY-41)`; active text colour swap has no explicit curve (fill handed to the pill) |  | tray/view.rs:541 |
| TRY-42 | Lane options (⋯) button + menu | a/b | a/b | dots `hover_fill` uses Rune's default hover motion, not TRY-42/0 (minor); menu `enter_only(.92, y −4)` on TRY-42/1 with instant exit as TS, but no top-left scale origin set (TS `transformOrigin: top left`) | unchanged | tray/view.rs:549, tray/view.rs:1834, ui/menu.rs:111 |
| TRY-43 | Lane create / rename input | n/a | n/a | instant: field swaps in with focus (`focus_when_shown`) |  | tray/view.rs:576, tray/mod.rs:789 |
| TRY-44 | New lane "+" button | a | a | `hover_fill_at(CHIP_HOVER, TRY-41)` + icon `group_color` (same CSS 150 curve) |  | tray/view.rs:485 |
| TRY-45 | Per-row Move-to-lane button | a | a | hover fill on TRY-41's curve; chevron `rotate(π)` + `rotate_motion(TRY-45/1)` |  | tray/view.rs:1411 |
| TRY-46 | Per-row Move menu | a/b | a/b | `enter_only(.96, y −3)` on TRY-46/0, exit instant (TS exit never plays) (a); no top-left origin (b, minor); items hover via `tone_item` on TRY-41 | unchanged | tray/view.rs:1858, ui/menu.rs:111 |
| TRY-47 | Move side-effects | n/a | n/a | behaviour: `tray_move` clears selection, sets lanes, notice+Undo in the tap's commit, so rows exit and notice enters animated; `sfx.move` not ported |  | tray/mod.rs:906 |
| TRY-48 | Footer action bar collapse | b/d | b | opacity fade only (TRY-48 curve); no height 0↔auto on enter (slot appears at full height), exit slot collapses via `hold_layout`; switching to Board fades it out where TS removes it instantly. (d) footer appearing because a drop staged the first entry lands at once: `tray_drop_files` → `tray_task` → `handle.update` → `tx.animated()` reaches only the main window | d fixed (Tray causes); still no height reveal on enter | crates/quickboard-app/src/tray/view.rs:1666 |
| TRY-49 | "Save to board" button | a | a | press .95 on TRY-51 part 1 (same FRAMER_SCALE/PRESS preset); label and button mount with `Transition::none()` |  | crates/quickboard-app/src/tray/view.rs:1682 |
| TRY-50 | Footer Move menu | a | a | hover on TRY-41 (CSS_150), chevron `rotate_motion(TRY-50,0)`; popover `popover_motion`: in y6/scale .97/fade, out y4/.98, TRY-50 part 1; tap commits |  | crates/quickboard-app/src/tray/view.rs:1861, crates/quickboard-app/src/ui/menu.rs:122 |
| TRY-51 | Clear shelf button | a | a | hover TRY-41, press .95 TRY-51 part 1; `tray_clear` empties `board.tray` in the tap's commit so rows/footer/notice animate |  | crates/quickboard-app/src/tray/view.rs:1714, crates/quickboard-app/src/tray/mod.rs:939 |
| TRY-52 | Pause / Resume History button | a | a | hover TRY-41, press .95 TRY-52 part 1; label flips on the core refresh (instant, as TS) |  | crates/quickboard-app/src/tray/view.rs:1726 |
| TRY-53 | Clear-clips menu | a | a | as TRY-50: chevron TRY-53 part 0, `popover_motion` TRY-53 part 1, `Align::End`; clips cleared in the tap's commit |  | crates/quickboard-app/src/tray/view.rs:1880 |
| TRY-54 | Board-mode footer | b | b | TS has no motion; `board-footer` bar and its "Clear" button set no `Transition::none()`, so they take Rune's default fade in/out | unchanged | crates/quickboard-app/src/tray/view.rs:1646 |
| TRY-55 | Environment picker + menu | a/b | a/b | chevron TRY-55 part 0, hover TRY-41 (a); menu `enter_only` scale .92/y −4/fade, instant exit (a), but `Transition::scale` scales about the centre where TS uses origin top-left (b) | unchanged | crates/quickboard-app/src/tray/view.rs:772, :1910; crates/quickboard-app/src/ui/menu.rs:110 |
| TRY-56 | Category / filter chip (CatChip) | a | a | press .93 TRY-56 part 0; fill `.motion(TRY-56 part 1)` crossfade, no sliding pill; hover TRY-41 |  | crates/quickboard-app/src/tray/view.rs:636 |
| TRY-57 | Empty-state icon bob (LaneEmpty) | a | a | repeating `Sequence` y 0→−5→0 over 2.6 s ease-in-out; none under reduce |  | crates/quickboard-app/src/tray/view.rs:900 |
| TRY-58 | Clipboard-off empty state + "Turn on" | a | a | static icon, `Transition::none()` swap, "Turn on" press .96 TRY-58 |  | crates/quickboard-app/src/tray/view.rs:983 |
| TRY-59 | Clip row enter / exit / layout / press / hover | a/d | a | presence y8/.97/fade in, .94/fade out (TRY-59 parts 0/1), layout spring TRY-28, press .985, hover TRY-59 part 2: remove/clear/search animate (a). (d) a captured clip (the main case) lands at once with no enter or push-down: `watch::step` → `core.poll_clipboard` → `core_link` refresh `AppHandle::update` + `tx.animated()` reaches only the main window | core-driven clip changes animate (Tray causes) | crates/quickboard-app/src/tray/view.rs:1441, :1031; crates/quickboard-app/src/tray/watch.rs:53; crates/quickboard-app/src/core_link.rs:64 |
| TRY-60 | Clip paste flash | a | a | flash is a keyed one-shot `Sequence` (opacity 0→1→0, scale .96→1, 0.9 s) mounted from the paste task's result, so it plays in the Tray; image paste hides first, as TS |  | crates/quickboard-app/src/tray/view.rs:1044, crates/quickboard-app/src/tray/mod.rs:1048 |
| TRY-61 | Clip row action buttons | a | a | hover fill instant, Remove rose via `group_color`, press .85 on TRY-38 part 2 (FRAMER_SCALE) |  | crates/quickboard-app/src/tray/view.rs:1151 |
| TRY-62 | Clip Stage / Save side-effects | n/a | n/a | behaviour; "Staged in Shelf" notice enters with the tap; Save → `open_commit` from task result |  | crates/quickboard-app/src/tray/mod.rs:1115, :1138 |
| TRY-63 | Drag-out initiation | n/a | n/a | static; source row unchanged, `drag_out` + `on_drag_start` |  | crates/quickboard-app/src/tray/drag.rs:1, crates/quickboard-app/src/tray/view.rs:1401 |
| TRY-64 | Drag preview images (canvas-baked) | n/a | n/a | static; Rune's default row snapshot, not the TS canvas-baked cards (look differs, m4 "Not ported") |  | docs/parity/m4-tray.md:144 |
| TRY-65 | Native drag session behaviour | n/a | n/a | native |  | crates/quickboard-app/src/tray/drag.rs:1 |
| TRY-66 | Confidential items skipped on drag | n/a | n/a | behaviour; notice from `tray_drag_started` (input commit) |  | crates/quickboard-app/src/tray/drag.rs:177 |
| TRY-67 | Self-drop suppression | n/a | n/a | behaviour; no explicit 120 ms self-drop guard found, `on_drop_hover` sets `dropping` for any drag (unverified whether Rune filters own drags) |  | crates/quickboard-app/src/tray/view.rs:68 |
| TRY-68 | Shared Ghost/recoil constants (use-drag-out.ts) | n/a | n/a | dead in the tray (board/Summon consumers) |  | — |
| TRY-69 | Tray sound effects | n/a | n/a | sound; not ported (no sound player) |  | docs/parity/m4-tray.md:141 |
| TRY-70 | Clipboard capture / dedupe / caps | n/a | n/a | behaviour; 600 ms poll ported; the visible "clip appears" motion is TRY-59's (d) |  | crates/quickboard-app/src/tray/watch.rs:18 |
| TRY-71 | Nudge pill enter / exit | a/d | a | asymmetric y−16/.96/fade in, y−12/.97 out on TRY-71 (a); arrivals via core change → `core_link` `tx.animated()` in the main window animate. (d) drains made by Tray taps (`tray_clear`, `tray_remove`, mutated in the Tray window's commit → `tray_board_changed`) and the board's reveal from hidden land the pill at once in the main window | drains from Tray taps ask the main window for a cause | crates/quickboard-app/src/tray/nudge.rs:79, crates/quickboard-app/src/tray/mod.rs:939 |
| TRY-72 | Nudge count pop | a/d | a | keyed `nudge-count-{n}`, scale .6 `allow_small_scale` + fade on TRY-72 spring, old number instant (a); count drops from Tray taps land without the pop (same path as TRY-71) | count drops from Tray taps pop (main-window cause) | crates/quickboard-app/src/tray/nudge.rs:97 |
| TRY-73 | Nudge buttons | b | b | presses (.96 Add, .9 dismiss) use `motion.part("TRY-73", 0)`, the 150 ms hover preset, not part 1's 550/30 press spring; Review/dismiss `hover_fill` has no `hover_motion` (Rune default, not TRY-73's 150 ms) | unchanged | crates/quickboard-app/src/tray/nudge.rs:53 |
| TRY-74 | Nudge visibility logic | n/a | n/a | behaviour; `tray_nudge_changed` resets dismissal when the count rises |  | crates/quickboard-app/src/tray/nudge.rs:32 |

## CMT: Commit sheet

| ID | title | before | after | before: evidence | after: what changed or still differs | code location |
|---|---|---|---|---|---|---|
| CMT-01 | Overlay fade | a | a | scrim `Transition::opacity()` on CMT-01, static backdrop blur; mounts on the 2nd poll (`CommitSheet::poll` → `tray_poll` `tx.animated()`, main window) |  | crates/quickboard-app/src/tray/commit.rs:439, :130 |
| CMT-02 | Sheet enter / exit | a | a | in scale .93 + y12 + fade, out .97 + y6 + fade, CMT-02 (500/0.16); open/close/auto-close commits all animated in the main window; starts ≈100 ms late (two-poll mount) |  | crates/quickboard-app/src/tray/commit.rs:453 |
| CMT-03 | Header close button | a | a | hover fill instant (as TS), press .96 on CMT-03 part 0 |  | crates/quickboard-app/src/tray/commit.rs:527 |
| CMT-04 | Commit row enter / layout / exit | b/d | b | rows y6/fade in, .96/fade out, list layout spring CMT-04; exit uses part 1's *enter* curve (differs only in canonical). (d) rows drained while open by Tray taps (`tray_remove`/`tray_clear` mutate `board.tray` in the Tray window's commit) exit and reflow at once in the main window; m4 lists "the commit sheet's own row changes" as landing at once | d fixed (main-window cause on Tray drains); exit still on part 1's enter curve | crates/quickboard-app/src/tray/commit.rs:749, :633 |
| CMT-05 | Skip / include toggle | a/b | a/b | row opacity 1↔.45 `opacity_motion(CMT-05,0)`, press .96 CMT-05 part 2, hover instant (a); the button fill swap ink↔clear isn't marked instant, so it takes the inherited colour spring where TS is instant (b, minor) | unchanged | crates/quickboard-app/src/tray/commit.rs:717 |
| CMT-06 | Title input (skipped state) | n/a | n/a | static; `disabled(true).strike(..)` instant |  | crates/quickboard-app/src/tray/commit.rs:708 |
| CMT-07 | Commit button states | a/b | a/b | disabled opacity `opacity_motion(INSTANT)`, press .96 CMT-07 part 1 (a); done green fill not marked instant, so it takes the inherited colour spring where TS snaps (b, minor) | unchanged | crates/quickboard-app/src/tray/commit.rs:835 |
| CMT-08 | Commit button label swap | a | a | idle `Transition::opacity()` CMT-08 part 0; done label scale .6 `allow_small_scale` + fade, `enter_delay(idle.exit_duration())` (mode wait), no exit; `done` set in `tray_task` result with `tx.animated()` (main window) |  | crates/quickboard-app/src/tray/commit.rs:796, :822 |
| CMT-09 | Submit sequence | n/a | n/a | behaviour; one core transaction, toast, close after 520 ms via `commit_poll` (animated poll) |  | crates/quickboard-app/src/tray/commit.rs:271, :332 |
| CMT-10 | Auto-close / cancel cleanup | a/d | a | cancel (scrim/X/Esc) and core-driven drains (`core_link` → `apply_patch` → `commit_board_changed`, animated) play CMT-02's exit (a); a drain from a Tray tap runs `commit_board_changed` inside the Tray window's commit, so the sheet vanishes at once in the main window (d) | drains from Tray taps play CMT-02's exit (main-window cause) | crates/quickboard-app/src/tray/commit.rs:217, :237; crates/quickboard-app/src/tray/mod.rs:708 |
| CMT-11 | Opening from the tray (cross-window hand-off) | n/a | n/a | native; `tray_hide_now` + `open_board`, then the sheet's CMT-01/02 entrance (≈100 ms later than TS) |  | crates/quickboard-app/src/tray/commit.rs:169 |

## GLB: App-global

| ID | title | before | after | before: evidence | after: what changed or still differs | code location |
|---|---|---|---|---|---|---|
| GLB-01 | Provider stack and reduced-motion wiring | n/a | n/a | behaviour: app Reduce Motion reaches Rune through `Fx::new` → `cx.reduced_motion(true)` |  | crates/quickboard-app/src/ui/mod.rs:67 |
| GLB-02 | Toast enter | b/d | a | `offset(0,22)+scale(.9)+blur(4)`: offset travels, so the 4 px blur is dropped. Toasts pushed from Settings task commits (`settings_export_to`, import, `settings_clear_now`, recovery key) and `update_installed`'s failure toast land in `handle.update` closures with no `tx.animated()`, so those pop in at once. Board toasts (taps, `spawn_core`) animate | the slot rises and scales, the pill inside blurs 4 in place, so the blur survives; `push` marks its commit animated | crates/quickboard-app/src/ui/toast.rs:125; settings/mod.rs:279,392,444,486; update_flow.rs:91 |
| GLB-03 | Toast exit, auto-dismiss and cap | b | a | exit `offset(0,10)+scale(.92)+blur(2)`: the blur is dropped (offset travels). Expiry runs in `Toasts::poll` → `board_poll` marks `tx.animated()`, so the exit plays. The 2.2 s cap and max-3 are ported | exit blur 2 kept on the inner pill | crates/quickboard-app/src/ui/toast.rs:84,130; board/mod.rs:645 |
| GLB-04 | Toast stacking reflow | b | b | `.motion(GLB-04 spring).animate_layout()` reflows. The transition keeps Rune's default `pop_layout`, so the leaving toast leaves the flow at once and the stack slides while it fades. TS (sync mode) reflowed after the exit settled | unchanged | crates/quickboard-app/src/ui/toast.rs:136 |
| GLB-05 | Copy-failure toast icon shake | c | a | the Fingerprint icon in the AUTH_FAIL toast is static, with no x keyframes | the fingerprint shakes once (see SUM-46) | crates/quickboard-app/src/board/actions.rs:146,304 |
| GLB-06 | Confetti burst | c | a | no confetti anywhere on the board (m5 "Not ported": decorative) | `ui::confetti`: Confetti.tsx's 28 particles as sampled keyframes, fired by pinning, Finish and Open quickboard | docs/parity/m5-board.md:131 |
| GLB-07 | Milestone celebration | c | c | no milestone check: no three bursts and no "{n} items — your board is thriving!" toast | unchanged: no milestone check | (none) |
| GLB-08 | Mint mark (new-row highlight timer) | n/a | n/a | behaviour: `ui.minted` with a 1.5 s Timer, cleared in `board_timers` |  | crates/quickboard-app/src/board/actions.rs:447; board/mod.rs:667 |
| GLB-09 | Shader bake → cover swap | n/a | n/a | instant: core's generated covers decode and show at once (approved replacement) |  | crates/quickboard-app/src/board/covers.rs |
| GLB-10 | Flow-shader cover | n/a | n/a | static |  | crates/quickboard-app/src/board/covers.rs |
| GLB-11 | ShaderHeader live gradient | n/a | n/a | static: approved static covers (site canonical STATIC) |  | crates/quickboard-app/src/board/sheet.rs:84 |

## BRD: Main board

Notes: views ask for their curves through `fx.part`, and the shipped set is Canonical (`motion::DEFAULT_SET`). So "a" means the right shape with the site's preset, canonical or exact. Toasts, the zoom and the banners were checked against the Rune clamps: blur ≤ 4, and blur is dropped while an element travels.

| ID | title | before | after | before: evidence | after: what changed or still differs | code location |
|---|---|---|---|---|---|---|
| BRD-01 | Route crossfade (Home ↔ Settings) | b | b | there is no keyed route wrapper. `home` / `settings_page` swap and get only Rune's default fade (0.3 s in, 0.24 s out) at the same time: no 6 px blur, no `mode="wait"` exit-then-enter. The BRD-01 site is never asked for | unchanged | crates/quickboard-app/src/board/view.rs:37 |
| BRD-02 | Accessibility banner in/out | d/b | d/b | **in (d):** `ax_granted` flips in `check_notices`, called from `board_pictures` on the first poll after `core_ready`. `board_poll` marks `tx.animated()` only when `board_timers` changed, so on launch the banner just appears. **out (a):** a grant through the 2.5 s `ax_check` in `board_timers` animates, as does dismiss. **b:** the exit reuses the enter offset/scale (y −16, .96), not y −12, .97 (`EXIT_Y`/`EXIT_SCALE` unused) | unchanged: banners are the polish agent's | crates/quickboard-app/src/board/notices.rs:70,132; board/mod.rs:645,713,750 |
| BRD-03 | Accessibility banner buttons | b | b | presses .96 and .9 are ported (`fx.press`). The dismiss hover bg is `hover_fill_instant`, not the 150 ms `transition-colors` fade | unchanged | crates/quickboard-app/src/board/notices.rs:80,96 |
| BRD-04 | Update banner in/out | d/b | d/b | **in (d):** `update_found` lands from `check_for_update_quietly` (`handle.update(move \ | unchanged: banners are the polish agent's | s, _\ |
| BRD-05 | Update download progress fill | c | c | `update-progress` is `w_frac(p)` with no width motion, so it jumps. Its commits (`progress_handle.update`) also carry no `tx.animated()` | unchanged: banners are the polish agent's | crates/quickboard-app/src/board/notices.rs:182; update_flow.rs:84 |
| BRD-06 | Update banner buttons | b | b | install .96 and dismiss .9 presses are ported. The dismiss hover bg is instant, not 150 ms | unchanged | crates/quickboard-app/src/board/notices.rs:80,96 |
| BRD-07 | "New item" magnetic pull | c | a | not ported (m5 "Not ported") | New item leans toward the pointer (x·.2, y·.32) on a `Live` offset smoothed by FOLLOW 300/18; no rebuild per move | crates/quickboard-app/src/board/view.rs:115 |
| BRD-08 | "New item" press | a | a | `press_site(…, "BRD-08", 0)` scale .96 |  | crates/quickboard-app/src/board/view.rs:139 |
| BRD-09 | "New item" sheen sweep | c | a | no sheen layer (m5 "Not ported") | `ui::sheen`: the 110° white .22 band sweeps ±1.3 widths on hover | crates/quickboard-app/src/board/view.rs:115 |
| BRD-10 | "Quick find" row hover / press | a | a | instant hover fill and the .96 press (`fx.press`) |  | crates/quickboard-app/src/board/view.rs:174 |
| BRD-11 | Nav row hover / press / active text | a | a | instant hover, an instant active weight/colour swap, and the .96 press |  | crates/quickboard-app/src/board/view.rs:300 |
| BRD-12 | Active pill slide (sb-nav) | a | a | `matched("sb-nav").matched_in_place().matched_motion(BRD-12 spring)` |  | crates/quickboard-app/src/board/view.rs:332 |
| BRD-13 | Active pill slide (sb-env) | a | a | the same matched pill with id "sb-env" on BRD-13's spring. `go_env` is a tap commit |  | crates/quickboard-app/src/board/view.rs:332 |
| BRD-14 | Sidebar count badges (slot-text roll) | b | b | the whole number is one keyed text with `Transition::roll(Edge::Top)`. Unchanged digits still move, and there's no 45 ms per-digit stagger, tilt, overshoot curve or cell-width ease. The chip mounts and unmounts at 0 with Rune's default fade, not instantly | unchanged: one roll for the whole number | crates/quickboard-app/src/board/view.rs:363 |
| BRD-15 | "Environments" chevron rotate | a | a | `rotate(0 / −π/2).rotate_motion(BRD-15)`, plus the header press |  | crates/quickboard-app/src/board/view.rs:385 |
| BRD-16 | Environment list collapse / expand | b | b | opacity only (`Transition::opacity()` on BRD-16's curve). No `height 0↔auto` clip reveal | unchanged | crates/quickboard-app/src/board/view.rs:439 |
| BRD-17 | "New environment" (+) button | a | a | instant hover fill and the .96 press |  | crates/quickboard-app/src/board/view.rs:415 |
| BRD-18 | Environment row "Manage" (…) reveal | b | b | `group_opacity(0,1)` without `group_motion`, so it fades on the group's default hover curve where the TS was instant. The TS press drop (~11 pt) is deliberately not copied | unchanged | crates/quickboard-app/src/board/view.rs:488 |
| BRD-19 | Profile card | a | a | instant hover fill, the .96 press, and the avatar cover shown at once |  | crates/quickboard-app/src/board/view.rs:515 |
| BRD-20 | Back button reveal (folder open) | b | b | `Transition::opacity().hold_layout()`: the fade is ported, and on exit the slot collapses smoothly. On enter the button takes its full 28 pt at once, so the title jumps right instead of sliding with a `width 0→28` | unchanged | crates/quickboard-app/src/board/view.rs:666 |
| BRD-21 | Title swap | b | b | `blur(5)+opacity`, `enter_delay(exit)` gives `mode="wait"`. The blur is clamped to 4 px | unchanged: blur capped at 4 pt (TS 5) | crates/quickboard-app/src/board/view.rs:686 |
| BRD-22 | Subtitle item count (slot-text roll) | b | b | one `roll(Edge::Top)` on the whole number keyed `count-{n}`, with none of slot-text's per-character cells (stagger, tilt, overshoot, width ease, unchanged digits still). Search typing is an instant commit in Rune (text edits), so the count snaps while typing | unchanged: one roll for the whole number | crates/quickboard-app/src/board/view.rs:700 |
| BRD-23 | Search field | n/a | n/a | static |  | crates/quickboard-app/src/board/view.rs:741 |
| BRD-24 | Type-filter trigger | a | a | instant hover, the .96 press, and the label swapping at once |  | crates/quickboard-app/src/board/view.rs:762 |
| BRD-25 | Type-filter dropdown open / close | b | b | `Transition::scale(.95)+opacity` on UI-03's curve (the same preset as BRD-25). The scale is about the menu's centre (`Transition::scale`), not the trigger corner (Radix transform-origin) | unchanged | crates/quickboard-app/src/ui/menu.rs:78 |
| BRD-26 | Type-filter items | a | a | `fx.hover_fill` (BRD-46's 150 ms) on unchosen items. The chosen one gets a check and no fill |  | crates/quickboard-app/src/ui/menu.rs:26 |
| BRD-27 | Tray button hover lift / press | b | b | the press is ported (`press_site "BRD-27"`). The `whileHover y −1` lift is missing (no hover offset). The hover bg is instant, as in the TS | unchanged: no hover lift | crates/quickboard-app/src/board/view.rs:853 |
| BRD-28 | Tray first-run pulse dot | d/b | d/b | **d:** `tray_pulse` is set in `board_pictures` (poll, at `env_init`), whose commit isn't marked, so on launch the dot appears with no pop. Remounts on returning to Home, and the exit on tap (`board_show_tray`), animate. **b:** `scale(0.5).allow_small_scale()` starts at .5, not 0, so the ~1.2 overshoot pop is muted | unchanged: set in `board_pictures`' unmarked poll | crates/quickboard-app/src/board/view.rs:830; board/mod.rs:727 |
| BRD-29 | Tray pulse ping halo | c | a | no ping halo, only the static 6 pt dot | the 25% ink halo scales to 2 and fades by 75% of a 1 s loop; still under Reduce Motion | crates/quickboard-app/src/board/view.rs:830 |
| BRD-30 | View zoom transition | b | b | the view is keyed `view-{view_gen}`, with `scale_anchor(.56 at press / 1.1 at centre 28%)+blur(18)+opacity` running simultaneously (pop_layout). The blur is clamped from 18 px to 4 px. Scale .56 is fine (`allow_small_scale`) | unchanged | crates/quickboard-app/src/board/view.rs:879 |
| BRD-31 | Folder zoom origin | n/a | n/a | behaviour. The origin is the press point (`tx.press_point` via `read_layout`), not the card centre. Keyboard uses 0.5/0.5 |  | crates/quickboard-app/src/board/folders.rs:245 |
| BRD-32 | Folder background re-raster nudge | n/a | n/a | behaviour (a WebKit workaround, not needed) |  | n/a |
| BRD-33 | Item rows enter / exit / reorder | b/d | b | **a:** enter `offset(0,8)+opacity`, exit opacity, `enter_delay(min(i,12)·20ms)`, layout spring. Pin/add/delete animate through `spawn_core` and `core_link`'s `tx.animated()`. **b:** search typing is an instant commit, so rows vanish and appear at once while filtering. The index delay isn't applied to layout moves and exits. **d:** first paint: `core_ready` lands in `core_link::connect`'s `handle.update` with no `tx.animated()`, so the launch cascade doesn't play | the launch's first board now cascades in (core_ready landing animated); the b parts remain | crates/quickboard-app/src/board/rows.rs:63; core_link.rs:57 |
| BRD-34 | Item list container resize | a | a | `.motion(BRD-34 spring).animate_layout()` on the list box |  | crates/quickboard-app/src/board/rows.rs:65 |
| BRD-35 | Section blocks appear / disappear | b | b | sections and folder cards have no transition, so in animated commits they take Rune's default 0.3/0.24 s fade. The TS mounted and unmounted them at once | unchanged | crates/quickboard-app/src/board/rows.rs:31; board/folders.rs:60 |
| BRD-36 | Empty state entrance | b | b | the children rise (`offset(0,10)+opacity`) at 50/140/230/320 ms, as in the TS. But they also exit with the fade and travel, where the TS unmounted at once. Reached by search typing, the state lands with no stagger (instant commit) | rise on STORY (0.5 s EMIL_OUT); still fades out where the TS unmounted at once | crates/quickboard-app/src/board/rows.rs:342 |
| BRD-37 | Empty-state floating glyph | c | a | the tile is static, with no `qb-float` loop (m5 "Not ported") | the tile floats 0 → −6 → 0 pt over 3.6 s, ease-in-out, looping | crates/quickboard-app/src/board/rows.rs:350 |
| BRD-38 | Empty-state CTA | c/b | a/b | **c:** no hover sheen. **b:** `Button::build` adds a .96 press where the TS press was dead (framer's inline transform beat `.qb-press`) | sheen added (a); the .96 press the TS lacked remains (b) | crates/quickboard-app/src/board/rows.rs:394; ui/button.rs:146 |
| BRD-39 | Environment switching (composite) | b | b | `go_env` bumps `view_gen` and clears `category`, so every env switch runs the full BRD-30 cross-zoom (scale 1.1 + blur), and rows remount instead of fading out, staggering in and FLIPping shared rows. In the TS the key didn't change and an open folder stayed open | unchanged | crates/quickboard-app/src/board/mod.rs:354 |
| BRD-40 | Folder 3D tilt | a | a | `perspective(700).rotate_x/y` toward the pointer on BRD-40's spring, back to 0 on leave. Skipped under reduced motion |  | crates/quickboard-app/src/board/folders.rs:144 |
| BRD-41 | Folder cursor spotlight | c | a | not ported (m5 "Not ported") | white .35 radial spotlight (r 170) follows the pointer on a `Live` offset, fades in on BRD-41 part 1 | crates/quickboard-app/src/board/folders.rs:79 |
| BRD-42 | Folder hover lift / press | a | a | `offset(0,−4)` while hovered, `press_scale(.985)`, both on BRD-42's spring |  | crates/quickboard-app/src/board/folders.rs:160 |
| BRD-43 | Folder hover shadow | c | a | `with_shadow(e, shadow::CARD)` is fixed, with no card-hover shadow on hover | a CARD_HOVER shadow layer fades in on LIFT (BRD-43) | crates/quickboard-app/src/board/folders.rs:167 |
| BRD-44 | Folder "Edit" (…) button | a | a | `group_opacity(0,1)` on BRD-44 (INSTANT), plus the .96 press |  | crates/quickboard-app/src/board/folders.rs:125 |
| BRD-45 | Folder cover swap | n/a | n/a | instant (the core cover or photo shows at once) |  | crates/quickboard-app/src/board/folders.rs:100 |
| BRD-46 | Row hover background | a | a | `fx.hover_fill(#f6f6f9)` on BRD-46's curve (150 ms CSS / canonical HOVER), hover is input. |  | crates/quickboard-app/src/board/rows.rs:277; crates/quickboard-app/src/ui/mod.rs:104 |
| BRD-47 | Row actions reveal | a | a | `group_opacity(0,1)` rides the row's hover track (BRD-46 curve, same 150 ms). |  | crates/quickboard-app/src/board/rows.rs:299 |
| BRD-48 | Copy icon → check crossfade | c | a | Glyph param flips Copy→Check in place (`if copied {Check} else {Copy}`): no scale .25, opacity or blur crossfade either way. | `rows::copy_check` cross-fade (scale .25, fade, blur 4) | crates/quickboard-app/src/board/rows.rs:303 |
| BRD-49 | "Copied to clipboard" line and toast | a/b | a/b | Toast: pushed in `copy_landed` under `spawn_core`'s `tx.animated()` (a). Line: keys `value`→`copied` swap in an animated commit, so Rune's default fade (0.3 in / 0.24 out) crossfades it, and again on revert (board_poll marks animated); TS swaps instantly (b). | unchanged | crates/quickboard-app/src/board/rows.rs:209; crates/quickboard-app/src/board/actions.rs:123 |
| BRD-50 | Favorite star pop | c | a | `ui::star::star` only swaps outline/filled gold; no scale [1,1.4,1] / rotate −14° keyframes, on pin or on mount. | the pinned star pops 1 → 1.4 → 1 with −14° on mount (0.45 s) | crates/quickboard-app/src/ui/star.rs:20; crates/quickboard-app/src/board/rows.rs:328 |
| BRD-51 | Favorite spark burst | c | a | No spark dots anywhere; m5-board.md lists BRD-51/52 sparks and confetti as not ported. | 7 gold sparks burst from the star on pin | crates/quickboard-app/src/board/rows.rs:333 (pin button, no burst) |
| BRD-52 | Pin / unpin feedback (confetti and toasts) | a/c | a | Toasts: pushed in `toggle_pin` from the tap's own commit (a). Confetti at the star: not ported (c). | confetti fires at the pointer on pin | crates/quickboard-app/src/board/actions.rs:152 |
| BRD-53 | Pin toggle → row changes section (composite) | b | b | Pin lands via core_link refresh with `tx.animated()`: row exits (opacity) and enters Pinned (y 8 + fade, 20 ms stagger), siblings `animate_layout` (a). But the Pinned section col has no `Transition::none()`, so it gets Rune's default 0.3 s fade in / 0.24 s out where TS mounts/unmounts it instantly; star doesn't pop on remount (BRD-50). | unchanged | crates/quickboard-app/src/board/rows.rs:31-96; crates/quickboard-app/src/core_link.rs:66 |
| BRD-54 | Row favorite / copy buttons: hover and press | b | b | Hover bg instant (a), but `fx.press(…, PRESS_SCALE 0.96)` adds a press scale TS doesn't have (no .qb-press, no whileTap). | unchanged | crates/quickboard-app/src/board/rows.rs:315,334 |
| BRD-55 | New-row mint highlight | b | a | Only `offset(0, -MINT_RISE)`+opacity on 1.15 s: offset is +9 (enters from below; CSS is translateY(−9)→0, from above), no tile-tint background → transparent fade, opacity not front-loaded (0→1 by 16%). Set in `sheet_landed` task (animated); relies on it landing before core_link brings the row. | drops from −9 pt under its tile tint fading to clear over 1.15 s (EMIL_OUT), as keyframes | crates/quickboard-app/src/board/rows.rs:282-287; crates/quickboard-app/src/board/actions.rs:447 |
| BRD-56 | Drag-out: row dims to ghost | c | c | `.drag_out(…)` only; no opacity .45 / z-index while dragging. | unchanged: Rune's `drag_out` reports no drag start | crates/quickboard-app/src/board/rows.rs:278-281 |
| BRD-57 | Drag-out: thumbnail recoil | c | c | No scale [1,.84,1] recoil on the tile at drag start. | unchanged: no drag-start hook for the recoil | crates/quickboard-app/src/board/rows.rs:179-200 |
| BRD-58 | Drag-out: native drag preview | n/a | n/a | native (Rune's default snapshot preview, not the canvas-baked card/chip art; noted in m4-tray.md). |  | crates/quickboard-app/src/board/actions.rs:865 |
| BRD-59 | Thumbnail pop-in | a | a | Decoded thumb replaces the icon in a poll commit (`board_pictures`, unanimated unless a timer fired that frame): instant, as TS. |  | crates/quickboard-app/src/board/rows.rs:176-200 |
| BRD-60 | File drop onto the board | n/a | n/a | static (no drop handler in board or main window, as TS). |  | — |
| BRD-61 | Keyboard focus on board elements | n/a | n/a | native (Rune's default focus ring on focusable rows/cards). |  | crates/quickboard-app/src/board/rows.rs:229 |
| BRD-62 | Item card tilt, spotlight, lift, press, shadow | n/a | n/a | dead (ItemCard unmounted in TS). |  | — |
| BRD-63 | Item card grab (drag-out) | n/a | n/a | dead |  | — |
| BRD-64 | Item card copy pulse ring | n/a | n/a | dead |  | — |
| BRD-65 | Item card action buttons | n/a | n/a | dead |  | — |
| BRD-66 | Combobox (free-text with suggestions) | b | b | Popup: TS appears/disappears instantly (canonical part 1 FADE_QUICK = fade only); Rune slides it 4 pt + fades on part 0's curve (the focus-ring preset). Focus border/ring: Rune `focus_border`/`focus_ring` on its default focus curve, not 140 ms. Option hover fades on BRD-46 (a). | unchanged | crates/quickboard-app/src/ui/combobox.rs:59,75-76; crates/quickboard-app/src/ui/input.rs:33-35 |
| BRD-67 | Select (styled single-select) | a | a | Chevron rotates on SET-05/0 (150 ms), press .96 on SET-05/2, popup `Transition::none()`, option hover instant: all as catalog. |  | crates/quickboard-app/src/ui/select.rs:38,64,81,96 |

## UI: Shared primitives

| ID | title | before | after | before: evidence | after: what changed or still differs | code location |
|---|---|---|---|---|---|---|
| UI-01 | Button | n/a | n/a | dead (shadcn primitive unused in TS; Rune borrows its preset for `Fx::press`). |  | crates/quickboard-app/src/ui/mod.rs:90 |
| UI-02 | Tooltip content | n/a | n/a | dead |  | — |
| UI-03 | DropdownMenu content / sub-content | n/a | n/a | dead (Rune's own menus borrow the preset). |  | crates/quickboard-app/src/ui/menu.rs:86 |
| UI-04 | DropdownMenu items | n/a | n/a | dead |  | — |
| UI-05 | Switch | n/a | n/a | dead |  | — |
| UI-06 | Input / Textarea | n/a | n/a | dead |  | — |
| UI-07 | Badge | n/a | n/a | dead |  | — |
| UI-08 | Label | n/a | n/a | dead |  | — |

## SHT: Sheets and modals

| ID | title | before | after | before: evidence | after: what changed or still differs | code location |
|---|---|---|---|---|---|---|
| SHT-01 | ui/Dialog overlay + content enter/exit | n/a | n/a | dead (shadcn scaffolding, no importers in the reference) |  | — |
| SHT-02 | ui/Sheet overlay + side panel | n/a | n/a | dead (shadcn scaffolding, no importers) |  | — |
| SHT-03 | Detail overlay fade | a | a | black/35 + 2 pt blur scrim, opacity on SHT-03; opens and closes on press/key (input) |  | crates/quickboard-app/src/board/detail.rs:26, ui/modal.rs:127 |
| SHT-04 | Detail card enter/exit | a/b | a/b | card scale .96 to 1, exit .97, on SHT-04; the two-card crossfade when ⌘K picks another item while it's open is missing (card key is fixed at `detail`, so the content swaps in place) | unchanged | board/detail.rs:26, ui/modal.rs:132 |
| SHT-05 | Detail icon badge lift-in | a | a | scale .5 (`allow_small_scale`, at the floor) + y 6 + opacity, 0.05 s delay |  | board/detail.rs:164 |
| SHT-06 | Detail body rows stagger | a | a | offset y 8 + opacity, delays 0.10 + 0.06·i over title, meta, value and actions |  | board/detail.rs:150 |
| SHT-07 | Confidential reveal swap (dots ↔ value) | b | b | value blur 9 clamped to 4; no `mode="wait"`, so dots and value overlap; dots use part 0's 0.38 s curve, not part 1's 0.2 s. Reveal lands through spawn_core with `tx.animated()`; the auto-hide timer through board_poll (animated); lock-on-blur (`board_focus`, not an input) likely hides at once | curve moved to STORY; blur still capped at 4 pt | board/detail.rs:298-318, board/actions.rs:272 |
| SHT-08 | Photo cover hover | a | a | hover group fades the scrim and the expand chip on SHT-08 |  | board/detail.rs:64-96 |
| SHT-09 | Full-photo preview | b | b | card uses `card_site ("SHT-09",0)` (the scrim's 0.2 s tween) instead of the 0.5/0.16 spring; enter is .96, y 0 (from detail SPEC) instead of .9, y 10; exit .97, y 0 instead of .94, y 6; scrim black/45 with a 2 pt blur instead of /60 with 3 pt | unchanged | board/detail.rs:609-616 |
| SHT-10 | Preview close button | b | b | .96 press ported; the black/55 → 75 hover darken is missing (it's the white/70 glass `close_button`) | unchanged | board/detail.rs:630, ui/button.rs:191 |
| SHT-11 | Detail header buttons (star, close) | c | a/b | star pop, sparks and confetti are missing (only the instant gold swap and the toast); the close button gains a .96 press the TS lacked | the header star pops, bursts sparks and fires confetti (a); the close button's extra .96 press remains (b) | board/detail.rs:117-147, ui/star.rs, board/actions.rs:152 |
| SHT-12 | Detail action row presses | a | a | `fx.press` .96 on Customize/Edit/Delete and the Copy/Drag button |  | board/detail.rs:409, ui/button.rs:146 |
| SHT-13 | Copy button feedback | c | a | the Copy → Check icon crossfade (scale .25, blur 4, spring 0.3) is missing; `Button::icon` swaps the glyph at once. The label swap and the 1.2 s revert (board_poll, animated) match | Copy ↔ Check cross-fade in the button (`Button::glyph` + `rows::copy_check_in`) | board/detail.rs:455-465, ui/button.rs:135 |
| SHT-14 | Delete from detail | n/a | n/a | behaviour: confirm, then a spawn_core landing (`tx.animated()`) closes the detail with its exit and the toast |  | board/actions.rs:180-210 |
| SHT-15 | Edit hand-off | n/a | n/a | behaviour: `open_edit_item` sets the sheet and clears the detail in one press commit, so the exit and enter overlap as in the TS |  | board/mod.rs:415-440 |
| SHT-16 | Customize popover enter/exit | b | b | scale .95 + opacity on SHT-16, but anchored at the centre (`Transition::scale`, not `scale_anchor` bottom-left); exit goes to .95, not .96 | unchanged | board/detail.rs:584 |
| SHT-17 | Customize tint swatches | b | b | (minor) TS instant with no press: ours adds a .96 press, and the check glyph mounts with Rune's default 0.3 s fade; the pick lands via the core refresh (animated) | unchanged | ui/picker.rs:23-61, board/detail.rs:484 |
| SHT-18 | Customize icon grid + env pills | b | b | hover is `hover_fill_instant` where the TS fades `transition-colors` over 150 ms; adds a .96 press the TS lacked | unchanged | board/detail.rs:522, :558-561 |
| SHT-19 | New-item overlay | a | a | black/40 + 3 pt blur scrim on SHT-19; ⌘N (board_key capture, input), buttons, Esc |  | board/sheet.rs:23-28, ui/modal.rs:127 |
| SHT-20 | New-item card enter/exit | a | a | .93/y 12 in, .97/y 6 out on SHT-20 (offset travels but has no blur, so nothing is clamped); the auto-close at +480 ms goes through board_poll with `tx.animated()` |  | board/sheet.rs:23-28, board/mod.rs:688 |
| SHT-21 | Live ShaderGradient header | n/a | n/a | static: generated cover (approved) |  | board/sheet.rs:84 |
| SHT-22 | Preview icon pop | b | a | `Transition::scale(0.4).allow_small_scale()` stops at the 0.5 floor; the 0.13 s delay and spring are right | pops from .4 as keyframes on the baked spring, 0.13 s delay | board/sheet.rs:121-140 |
| SHT-23 | Live preview text | n/a | n/a | instant |  | board/sheet.rs:142-215 |
| SHT-24 | Form body stagger | a | a | offset y 10 + opacity, 0.16 + 0.06·i; three steps for a new item, two when editing |  | board/sheet.rs:222-228 |
| SHT-25 | Type segmented control | a | a | matched `type-seg` pill glides on SHT-25 (in place); hover instant; .96 press |  | ui/picker.rs:109-160 |
| SHT-26 | Text inputs focus | b | b | `focus_border`/`focus_ring` are set but no focus curve: the site is never asked for, so the 140 ms ease isn't applied (whatever Rune does by default, not verified) | unchanged | ui/input.rs:23-38 |
| SHT-27 | File picker button | a | a | .96 press; file name swaps at once after the dialog |  | board/sheet.rs:450-515 |
| SHT-28 | Confidential switch | a | a | knob offset on SHT-28 part 1, track colour on part 0, `animated_changes`; the row has no press (as in the TS) |  | ui/switch.rs:42-50, :97-118 |
| SHT-29 | Colour swatches | a/b | a/b | press a; (minor) the check glyph mounts with Rune's default 0.3 s fade where the TS shows ring and check at once | unchanged | ui/picker.rs:23-61 |
| SHT-30 | Submit → "Added to board" | a/b/c | a/b/c | bg swap instant a (lands via spawn_core, animated); label swap b: no `mode="wait"` (idle exit and done pop overlap), and the idle exit takes part 2's curve, not the 0.12 s tween; confetti c (none in the app); mint a (BRD-55 `minted`); close at +480 ms a | unchanged | board/sheet.rs:569-622, board/actions.rs:440-450 |
| SHT-31 | Environment modal overlay + card | a | a | `ModalSpec::sheet` on SHT-31 parts 0/1: scrim, card .93/12 → .97/6 |  | board/dialogs.rs:420, ui/modal.rs:49 |
| SHT-32 | Environment header icon re-pop (keyed) | b | a | re-keyed per pick (`icon_pops`), but scale .4 stops at the 0.5 floor, and the old tile plays its scale/fade exit where the TS removed it at once | the re-keyed tile pops from .4 (keyframes); the old one goes at once, as the TS removed it | board/dialogs.rs:96-115, :346-352 |
| SHT-33 | Environment icon grid | a | a | instant hover and selected colours; .96 press |  | ui/picker.rs:75-104 |
| SHT-34 | Environment name validation + actions | b | b | (minor) the "already exists" line mounts with Rune's default 0.3 s fade (TS instant); Delete's hover fades on BRD-46's 150 ms (TS instant) | unchanged | board/dialogs.rs:333-340, :397 |
| SHT-35 | Folder editor overlay + card | a | a | `ModalSpec::sheet` on SHT-35 |  | board/dialogs.rs:531 |
| SHT-36 | Folder live edits and actions | n/a | n/a | instant (live tint/cover; covers re-bake without motion, as the TS swapped) |  | board/dialogs.rs:470-525 |
| SHT-37 | Profile editor overlay + card | a | a | `ModalSpec::sheet` on SHT-37 |  | board/dialogs.rs:705 |
| SHT-38 | Profile avatar pop | a | a | scale .6 (`allow_small_scale`) + opacity on SHT-38 when it mounts |  | board/dialogs.rs:547-566 |
| SHT-39 | Profile live preview + save | n/a | n/a | instant |  | board/dialogs.rs:568-610 |
| SHT-40 | Cropper overlay + card | d | a | ModalSpec::dialog .94/10 is right, but the cropper mounts from `pick_image` → `open_file` callback → `open_cropper` → task `handle.update` (no `tx.animated()`) → `show_cropper`, so it appears at once; "Use image" closes it from the `use_crop` task (no animated), so it vanishes at once; only Cancel/✕/Esc animate the exit | the decode and use-crop landings mark their commits animated | board/actions.rs:688-730, :750-770, board/dialogs.rs:924 |
| SHT-41 | Crop interactions | n/a | n/a | behaviour: pan 1:1 on drag, zoom buttons step 0.2 with an instant hover and a .96 press |  | board/dialogs.rs:782-835 |
| SHT-42 | Confirm overlay + card | a/d | a | the delete item/folder/env, Clear all and recovery-key confirms open from a press, a; the Import confirm opens from `settings_import_from`'s task `handle.update` with no `tx.animated()`, so it lands at once, d. Also reduces with the app (the TS never did) | the Import confirm's landing is animated | ui/confirm.rs:100, settings/mod.rs:331-378 |
| SHT-43 | Confirm buttons | a | a | `Button::build` .96 press |  | ui/confirm.rs:54-63, ui/button.rs:146 |

## SET: Settings

| ID | title | before | after | before: evidence | after: what changed or still differs | code location |
|---|---|---|---|---|---|---|
| SET-01 | Profile card | a | a | Hover fill with `hover_motion(INSTANT)`; press .96 on SET-01/1. |  | crates/quickboard-app/src/settings/view.rs:223,249 |
| SET-02 | Stat tiles rolling numbers | b | b | Changed digits (new key) roll in from −0.6 lh / out to +0.5 lh with fade, 45 ms apart; refreshes arrive via core_link `tx.animated()` so they play. But digits have their own entrance + `enter_delay`, so they also roll in every time Settings mounts (TS static on mount), and the cell width change isn't eased. | unchanged | crates/quickboard-app/src/settings/view.rs:800-822 |
| SET-03 | Toggle switch (Settings) | b | b | Knob slides on SET-03/0, press .96 (a). Track colour fades on canonical HOVER where TS snapped (deliberate, m6 doc). Launch-at-login flip-back comes from a task `handle.update` without `tx.animated()`, so the knob snaps back (TS slides). | the login item's flip-back animates; the track colour fade is deliberate (m6) | crates/quickboard-app/src/ui/switch.rs:66-80; crates/quickboard-app/src/settings/mod.rs:211-226 |
| SET-04 | Segmented control (Density, Auto-hide secrets) | a | a | `tx.instant()` + `instant_changes()`: swaps on one frame; press .96 on SET-04/1. |  | crates/quickboard-app/src/ui/picker.rs:187-235 |
| SET-05 | Launch environment Select | a | a | Same `ui::select` as BRD-67: chevron 150 ms, popup instant, press .96. |  | crates/quickboard-app/src/ui/select.rs:38,64,81 |
| SET-06 | Backup button phase swap (Export / Import) | b/d | b | Working→Done lands in the export/import task's `handle.update` (no `tx.animated()`), Done→Idle in `settings_poll` via `m6_poll` (poll never marks animated): both swaps land at once (d). When it does play (Import's Idle→Working from the confirm tap), `offset(0,±3)` travels, so Rune drops the blur 4 (b). Idle content also plays its rise+fade every time Settings mounts (TS `initial={false}`). | d fixed: task results and `m6_poll` are animated | crates/quickboard-app/src/settings/view.rs:643-648; crates/quickboard-app/src/settings/mod.rs:278-298,391-405,576-590 |
| SET-07 | Backup "done" check + count | b/d | b | Check only mounts in the Done phase, which lands in an unanimated task commit, so it never pops (d). Even then `Transition::scale(0.25).allow_small_scale()` floors at 0.5 (b). Count static, as TS. | d fixed; the check still starts at .5, not .25 | crates/quickboard-app/src/settings/view.rs:603-622 |
| SET-08 | Backup button done colours | a | a | Catalog: instant (.qb-press). Code asks for a 0.3 s spring (`.motion`) but the Done/Idle commits are unanimated, so colours land at once anyway. |  | crates/quickboard-app/src/settings/view.rs:675 |
| SET-09 | Export feedback | n/a/d | n/a | Behaviour matches (dialog, swap, toast). Its toasts ("Exported N…", "Couldn't save backup") are pushed in the export task's `handle.update` without `tx.animated()`, so they appear with no GLB-02 entrance. | toasts animate from any commit (`Toasts::push` marks it) | crates/quickboard-app/src/settings/mod.rs:276-298 |
| SET-10 | Import feedback | n/a/d | n/a | Behaviour/copy match. Preview task (`settings_import_from`) and import task push their toasts and mount the "Import backup?" ConfirmDialog in unanimated `handle.update` commits: toast entrance and SHT-42 dialog entrance don't play. | toasts and the confirm animate | crates/quickboard-app/src/settings/mod.rs:331-410 |
| SET-11 | Clear all data | n/a/d | n/a | Confirm opens from a tap (animated); rows vanish and tiles roll via core_link (animated). The "All data cleared" toast comes from the clear task's `handle.update` (no `tx.animated()`): no entrance. | the toast animates | crates/quickboard-app/src/settings/mod.rs:441-452 |
| SET-12 | Updates section | b | b | Spinner: repeating 1 s `Sequence` rotate (a). Status lines from the check task land at once (a). But the tap that sets Checking removes an existing status line in an animated commit with Rune's default 0.24 s fade; TS removes it instantly. | unchanged | crates/quickboard-app/src/settings/view.rs:167-175,690-735; crates/quickboard-app/src/settings/mod.rs:553-570 |
| SET-13 | Onboarding "Replay" button | a/c | a/c | Press .96 via `row_button` (a); `.qb-shine` hover sheen not ported (c). | unchanged: no sheen on Replay (the row button's width isn't known to the sheen) | crates/quickboard-app/src/settings/view.rs:750-759 |
| SET-14 | Reduce motion toggle (what it actually switches) | n/a | n/a | behaviour (Rune applies it to every commit through `Fx::new` → `cx.reduced_motion`, a deliberate fix of TS's mount-time-only framer gate). |  | crates/quickboard-app/src/ui/mod.rs:73-81 |

## ONB: Onboarding

Paths: `ov` = crates/quickboard-app/src/onboarding/view.rs, `om` = crates/quickboard-app/src/onboarding/mod.rs. Unanimated commit paths named below. `onboarding_poll` (om:326) runs inside `m6_poll` (settings/mod.rs:600), which never calls `tx.animated()`. The first-launch overlay mounts in `core_link::connect` → `handle.update(|s,_| s.core_ready(..))` (core_link.rs:56), also with no `tx.animated()`. The Summon and Tray hotkeys reach the beat through `toggle_summon`→`show_summon`→`onboarding.saw_summon()` and `toggle_tray`→`show_tray`→`saw_tray()` (state.rs:355-409), again with no `tx.animated()`. One-shot `Sequence`s still play in those commits. Transitions and `*_motion` property changes land at once.

| ID | title | before | after | before: evidence | after: what changed or still differs | code location |
|---|---|---|---|---|---|---|
| ONB-01 | Overlay enter/exit | d/b | a | Enter: on first launch the overlay mounts in the `core_ready` commit (core_link::connect, no `tx.animated`), so there's no 0.45 s fade. Replay (Settings tap) fades correctly. Exit: "Open quickboard" ends in `onboarding_poll` `finish_at` → `onboarding_finish`, so the overlay vanishes in one frame. Skip (tap) exit plays, but blur 10 is clamped to 4 (scale 1.05 is fine). | enter fades on first launch; the exit grows to 1.05, fades and blurs 10 pt as properties (no clamp) | ov:305-318, om:354-360, core_link.rs:56 |
| ONB-02 | Ambient orbs drift | a | a | 3 repeating Sequences: [0, (dx,dy)+scale 1.12, 0] at d/2, 13/16/15 s, easeInOut per segment. Matches `ORBS`. |  | ov:116-137, quickboard-theme/src/onboarding.rs:78-110 |
| ONB-03 | Orb field cursor parallax | a/b | a | `offset((0.5−x/w)·44)` with `offset_motion(ONB-03)` on pointer move matches. The pointer starts at (0,0), so the field rests at +22/+22 pt until the first move (TS rests at 0). | the orbs follow the pointer on a `Live` offset (no rebuild per move), starting centred | ov:107-115, om:118 |
| ONB-04 | Radial highlight breathing | a | a | Repeating Sequence: opacity .65→1→.65, scale 1.05 at the midpoint, 7 s easeInOut. |  | ov:83-97 |
| ONB-05 | Diagonal light sweep | a | a | Sequence ±0.35·window width, d each way (mirror), repeating, easeInOut. |  | ov:139-168 |
| ONB-06 | Skip button | a/b | a | Hover 1.04, press .94 and hover fill all match. Its unmount at beat 5 (Continue tap) gets Rune's default 0.24 s fade; TS removes it instantly. | mounts and unmounts at once (`Transition::none()`) | ov:208-235, ov:340-350 |
| ONB-07 | Back button | a/b | a | Hover x −2 (`offset_motion`) and the group colour fade match. Mount/unmount at beats 1 and 5 get the default fade (TS instant). | mounts and unmounts at once | ov:358-383 |
| ONB-08 | Progress dots | a/d | a | `animated_width` 7→24 and fill on the SETTLE spring animate on taps. On the Save→Summon advance (`onboarding_poll` `advance_at`), width and colour jump. | the Save → Summon advance is animated | ov:386-407, om:344-353 |
| ONB-09 | Beat transition (container) | b/d | a | `Transition::scale(0.86)` / `scale(1.14)` without `allow_small_scale` are clamped to .9 / 1.1, so there's less zoom-through. The wait-mode delay is right. Save→Summon is entered in `onboarding_poll` (`enter_beat`), so the Save beat vanishes and the Summon beat lands whole. On first launch Hello mounts in `core_ready` and lands whole. | the beat zooms from .86 and out to 1.14 as properties on STORY 0.5 s; every advance animates | ov:411-438, om:344-353 |
| ONB-10 | Rise (staggered block entrance) | b/d | a | `offset(0,18)+opacity+blur(6)`: the travel drops the blur entirely. The 0.08+0.07i stagger is right. Rises land at once for first-launch Hello (`core_ready`) and the Save→Summon advance (poll). | blocks rise 18 pt and unblur 6 pt as properties from a from-pose, 0.08 + 0.07·i | ov:449-459 |
| ONB-11 | KineticText headline cascade | b/d | a | Per-char `offset(0,18)+blur(5)`: blur dropped (travels). The 0.028 s/char stagger and bases match. On first launch the "quickboard" wordmark cascade lands whole (`core_ready` commit). | characters rise 18 pt and unblur 5 pt, 28 ms apart; the first-launch wordmark too | ov:462-493, ov:571-577 |
| ONB-12 | PrimaryButton | b | a | Hover y −2, arrow x +3 and press .96 on SETTLE match. The shine bar (x −160%→560%, 0.7 s, sweeps back on hover-out) is missing. | the shine bar (skew 12°, white .25, blur 12) sweeps −160% → 560% on hover | ov:238-292 |
| ONB-13 | Hello logo flip, glow and float | b/d | a | scale .55 (`allow_small_scale`) + opacity is fine, and the glow and float Sequences match. rotateY −95→0 is driven by `entered`, which flips in `onboarding_poll` (`enter_due`, +0.02 s, before the 0.08 s entrance), so the rotation snaps unseen: no flip at all. On first launch the whole tile lands at once (`core_ready`). | the logo flips from rotateY −95° and .55 as properties on HERO | ov:520-568, om:337-343 |
| ONB-14 | SaveBeat input focus | b | a | Scale 1.012 + shadow on the `.motion(settle)` spring. Click-focus commits are instant in Rune (focus on pointer-down), so it snaps; Tab animates. Programmatic autofocus shows the ring and scale, where TS showed none (parity onb-02). | focus mirrored a frame later so the click-focus scale and shadow animate | ov:677-727 |
| ONB-15 | SaveBeat live card preview | b/d | a | rotateX −55° flip-up is missing (only y 24 + scale .9 + opacity). It mounts and unmounts on `on_edit` typing commits, which Rune applies instantly, so it pops in and out with no motion (parity: "no segment" to measure). | flips up from rotateX −55°, y 24, .9 a frame after typing mounts it | ov:629-646 |
| ONB-16 | OnboardCard tilt + sheen | c | a | `onboard_card` has no pointer handler, rotateX/Y or sheen gradient. `CARD_TILT_DEG` and `palette::SHEEN` are unused. | the card tilts on `Live` rotate x/y and its sheen follows the pointer | ov:1575-1627 |
| ONB-17 | Stamp: card squash | c | a | No scaleX/scaleY keyframes on the preview card while `stamping`. Only the stamp overlay is added. | scaleX/scaleY squash [1, .98, 1.09, .98, 1] / [1, .98, .87, 1.04, 1] over 0.55 s, stepped from the poll | ov:642-644, ov:730-833 |
| ONB-18 | Stamp: green impact flash | a | a | Sequence opacity 0→.16 at 30%→0, delay 0.14. |  | ov:733-741, ov:772-777 |
| ONB-19 | Stamp: shockwave ring | a | a | Sequence 48 pt ring: scale .5→1 at 25%→2.4, opacity 0→.85→0, delay 0.16. |  | ov:742-750, ov:779-785 |
| ONB-20 | Stamp: particle burst | b | a | 7 dots, 50 pt, scale →.3, delay 0.2 all match. The position path is re-keyed: 60% of the travel at the midpoint, then eased again (TS uses one OUT tween, ≈93% by the midpoint). | particle paths sampled from the TS's one OUT tween | ov:786-814 |
| ONB-21 | Stamp: badge slam | b | a | 1.9→1, −18°→−7°, opacity correct. The 520/12 bouncy spring is replaced by a single cubic overshoot (0.34,1.56,0.64,1) over max(settle, 0.35 s): one dip, no wobble. | the slam rides the baked 520/12 spring | ov:751-761, ov:815-831 |
| ONB-22 | SaveBeat → Summon hand-off timer | n/a | n/a | behaviour. The 720 ms `advance_at` is ported, but its commit is the unanimated poll (see ONB-09). |  | om:284-308, om:344-353 |
| ONB-23 | Keycap idle bob | a | a | Repeating Sequence y [0,−6,0], 1.8 s easeInOut. |  | ov:883-896 |
| ONB-24 | Keycap squash + ring on summon | b | a | Squash is a uniform `scale(0.94)` + y 5 at 40%, not scaleY .76 (no squash). The ring .85→1.45 / .85→0 is right. Both are Sequences, so they play on the hotkey commit. | the keycap squashes scaleY .76 and drops 5 pt (0.42 s), stepped from the poll | ov:872-882, ov:898-921 |
| ONB-25 | Headline swap (Summon + Tray) | d/b | a | The swap is a keyed `Transition` (`offset+blur(5)`, so blur is dropped). It is triggered by the global hotkey (`toggle_summon`/`toggle_tray` → `saw_*`, no `tx.animated`), so the headline swaps in one frame. Only "Show me instead" (tap) animates it. | the hotkeys ask the main window for a cause; the text keeps its 5 pt blur in place | ov:926-948, state.rs:379,408 |
| ONB-26 | Summoned card materialise | d/b | a | `Transition::scale(0.25).allow_small_scale()` is floored to .5, and blur 12 is clamped to 4. It is only reachable through the Summon hotkey (`show_summon`→`saw_summon`, no `tx.animated`), so the card just appears. | materialises from .25 with a 12 pt blur as properties, a frame after the hotkey | ov:1086-1092, state.rs:367-380 |
| ONB-27 | Light burst behind summoned card | a | a | Sequence opacity 1→0, scale .3→2.2, 0.7 s OUT. Plays on the hotkey commit. |  | ov:1050-1066 |
| ONB-28 | Portal rings | a | a | 3 Sequences .4→2.6/3.4/4.2, opacity .6→0, delays 0/.05/.10, per-ring durations. |  | ov:1067-1084 |
| ONB-29 | "Got it" pop-in | d/b | a | `Transition::scale(0.85)` is clamped to .9. On the Summon or Tray hotkey (no `tx.animated`) the button appears at once. It animates only after "Show me instead". | pops from .85 (allow_small_scale) and animates on hotkey paths | ov:950-961 |
| ONB-30 | SetupRow hover + "on" glow | a/d | a | Hover x 2 and the on/off shadow on `.motion(settle)` animate on taps (both switches flip optimistically in the tap). The paste row's glow flips through the Accessibility poll (`onboarding_poll` `ax_due`), so it lands at once. | the paste row's glow flip animates (poll marked) | ov:1313-1404, om:361-373 |
| ONB-31 | SetupRow icon chip pulse | b | b | Sequence [1,1.28,1] peaks at 40% (TS 50%). Chip bg and icon colours swap instantly: the `chip-{on}` remount uses `Transition::none()` (TS 0.42 s tween). | curve moved to BURST; still peaks at 40% and the chip colours swap at once | ov:1326-1355 |
| ONB-32 | Accessibility "Enable" → check badge | d/b/c | a | The badge mounts in the Accessibility poll (`onboarding_poll` `ax_due`, no `tx.animated`), so it lands at once. Its `scale(1.7)` is clamped to 1.1 anyway, rotate −16→0 is missing and the inner ring .8→2.3 is missing. Enable's hover y −1 is missing; press .94 is right. | the granted badge and its rings are baked sequences, mounted in an animated poll commit | ov:1167-1210, om:361-373 |
| ONB-33 | Onboarding toggle | a | a | Knob on ONB-33 KNOB (620/32), press .9. The track fades on the canonical hover curve (TS 150 ms CSS), and the flip lands in the tap. The parity measurement matches within a frame. |  | ui/switch.rs:68-131, ov:1211-1226 |
| ONB-34 | "All systems go" bloom | a | a | Sequence opacity .7→0, scale .5→1.9, 208×96. Plays even when the poll completes the condition. |  | ov:1228-1246 |
| ONB-35 | Finish hero pop + ring | a | a | `scale(0.5).allow_small_scale()` + opacity on ONB-35; ring Sequence .6→1.6 / .7→0, delay +0.15. Entered by the Continue tap. |  | ov:1414-1419, ov:1455-1477 |
| ONB-36 | Finish hero wobble | a | a | Repeating Sequence rotate 0/−4°/4°/0 at thirds, 4 s, delay 0.8. |  | ov:1420-1453 |
| ONB-37 | Finish confetti volley | c | a | No confetti anywhere in the app (`grep confetti` finds nothing). `timers::ONB_FINISH_CONFETTI` is unused. | three bursts at Finish, 0.24 / 0.48 / 0.62 s after the beat exit | ov:1408-1502 |
| ONB-38 | LoopingCard self-typing loop | a | a | 45/180/36/330/1150/340/120 ms steps in `loop_step`, saved Item first. The text changes need no motion. |  | om:382-449, ov:1505-1512 |
| ONB-39 | LoopingCard stamp badge | d/b | a | `stamped` flips in `loop_step` (`onboarding_poll`, no `tx.animated`), so the badge enters and exits in one frame on every loop. Its scale 1.7 is clamped to 1.1 anyway, rotate −16→−8 is static −8 and the inner ring .8→2.2 is missing. | the stamp badge slams on its baked spring each loop (poll marked) | ov:1521-1553, om:421-440 |
| ONB-40 | LoopingCard clear blur | d | a | `opacity_motion`/`blur_motion` to .7 / 12 are correct, but `clearing` flips in `loop_step` (poll commit), so the blur jumps on and off each loop. | the clear blur animates each loop | ov:1513-1520, om:413-423 |
| ONB-41 | "Open quickboard" exit sequence | c/d | a | The confetti is missing. The +280 ms timer is ported, but `finish_at` fires `onboarding_finish` in `onboarding_poll`, so the ONB-01 exit doesn't play and the overlay vanishes. | confetti, then the overlay's ONB-01 exit | om:273-280, om:354-360 |
| ONB-42 | Welcome curtain + drifting mesh | n/a | n/a | dead |  |  |
| ONB-43 | Welcome logo, wordmark, tagline, button | n/a | n/a | dead |  |  |
| ONB-44 | Welcome confetti + dismiss | n/a | n/a | dead |  |  |

## Summary

Counts by most severe part (d > c > b > a > n/a): `a/d` counts as d, `c/a` as c.

**Before the motion pass (43d5ef6):**

| section | ids | a | b | c | d | n/a |
|---|---|---|---|---|---|---|
| SUM | 48 | 8 | 0 | 8 | 3 | 29 |
| CMD | 7 | 0 | 2 | 0 | 0 | 5 |
| TRY | 74 | 33 | 11 | 0 | 9 | 21 |
| CMT | 11 | 4 | 2 | 0 | 2 | 3 |
| GLB | 11 | 0 | 2 | 3 | 1 | 5 |
| BRD | 67 | 18 | 20 | 14 | 4 | 11 |
| UI | 8 | 0 | 0 | 0 | 0 | 8 |
| SHT | 43 | 17 | 12 | 3 | 2 | 9 |
| SET | 14 | 4 | 3 | 1 | 5 | 1 |
| ONB | 44 | 13 | 9 | 3 | 15 | 4 |
| **Total** | **327** | **97** | **61** | **32** | **41** | **96** |

**After it:**

| section | ids | a | b | c | d | n/a |
|---|---|---|---|---|---|---|
| SUM | 48 | 13 | 0 | 6 | 0 | 29 |
| CMD | 7 | 2 | 0 | 0 | 0 | 5 |
| TRY | 74 | 40 | 12 | 0 | 1 | 21 |
| CMT | 11 | 5 | 3 | 0 | 0 | 3 |
| GLB | 11 | 4 | 1 | 1 | 0 | 5 |
| BRD | 67 | 29 | 21 | 3 | 3 | 11 |
| UI | 8 | 0 | 0 | 0 | 0 | 8 |
| SHT | 43 | 22 | 11 | 1 | 0 | 9 |
| SET | 14 | 4 | 5 | 1 | 0 | 4 |
| ONB | 44 | 39 | 1 | 0 | 0 | 4 |
| **Total** | **327** | **158** | **54** | **12** | **4** | **99** |

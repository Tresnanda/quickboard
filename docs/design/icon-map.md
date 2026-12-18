# Icon map: lucide → Hugeicons Free

The Rune app draws its icons from **Hugeicons Free** (`@hugeicons/core-free-icons` **4.5.0**, MIT, Stroke Rounded), an
approved exception to v1 parity (issue #7, 2026-12-19). The Tauri app keeps lucide (`lucide-react` 1.21.0) until it
is retired.

This table covers every lucide icon imported in `src/` (66). It is also the generator's input:
`crates/quickboard-theme/tools/gen-icons.sh` reads the first two columns and writes
`crates/quickboard-theme/src/icons/generated.rs` (the SVGs) and the review sheet
[`icon-map.png`](icon-map.png) (lucide on the left of each pair, Hugeicons on the right).

**Parity rule.** Compare size, weight and alignment, not glyph shapes. Hugeicons are drawn on a 24 × 24 grid with a
1.5 stroke; lucide uses 2. The app passes lucide a `size` (9–36 pt, mostly 12–17) and often a `strokeWidth` (1.6–3.2, mostly 1.85–2.6); to keep the
visual weight, the Rune app should scale the Hugeicons stroke by the same ratio (for example lucide `strokeWidth 2.6`
→ Hugeicons `2.6 × 0.75 ≈ 1.95`). The embedded SVGs keep the source's `viewBox="0 0 24 24"`, `stroke-width="1.5"`
and `currentColor`.

**Weak matches** (marked ⚠): no Hugeicons Free glyph has the same shape; the pick is the nearest one.

| lucide | Hugeicons | note |
|---|---|---|
| `ArrowLeft` | `ArrowLeft02Icon` | Arrow with shaft. Board back button. |
| `ArrowRight` | `ArrowRight02Icon` | Arrow with shaft. Onboarding primary button. |
| `ArrowUpCircle` | `CircleArrowUp02Icon` | Update banner and Settings updates. |
| `Bookmark` | `Bookmark01Icon` | Clip "Save"; icon picker `bookmark`. |
| `Box` | `BoxIcon` | Cube. Sidebar "All environments". |
| `Briefcase` | `Briefcase01Icon` | Icon picker `briefcase`. Adds a clasp band. |
| `Calendar` | `Calendar03Icon` | Icon picker `calendar`. Dotted grid instead of an empty face. |
| `Check` | `Tick02Icon` | The app's most used glyph (15 files): checks, badges, toasts. |
| `CheckCheck` | `TickDouble02Icon` | Tray select-all. |
| `ChevronDown` | `ArrowDown01Icon` | Hugeicons' `ArrowDown01` is the chevron. Selects, collapse. |
| `ChevronLeft` | `ArrowLeft01Icon` | Summon environment back pill. |
| `ChevronRight` | `ArrowRight01Icon` | Dropdown sub-menus (dead `ui/` code). |
| `ChevronsUpDown` | `UnfoldMoreIcon` | Sidebar environment switcher. |
| `Circle` | `CircleIcon` | Dropdown radio dot (dead `ui/` code). |
| `Clipboard` | `Task01Icon` | ⚠ No plain clipboard in Free (`ClipboardIcon` is two tilted cards); `Task01` is a clipboard with two lines. Onboarding "Remember what you copy". |
| `ClipboardList` | `ClipboardListIcon` | Summon and Tray clipboard rows. |
| `Code` | `CodeIcon` | Code items, type filter, icon picker. |
| `Copy` | `Copy01Icon` | CopyCheck idle glyph. |
| `CornerDownLeft` | `CornerDownLeftIcon` | ↵ paste hints. |
| `CreditCard` | `CreditCardIcon` | Icon picker `card`. |
| `Database` | `DatabaseIcon` | Icon picker `database`. |
| `Download` | `Download01Icon` | Drop overlays, backup export. |
| `FileText` | `FileTextIcon` | File items and type filter. |
| `Fingerprint` | `FingerPrintIcon` | ⚠ Fewer ridges than lucide's; reads as a fingerprint at 14 pt. Touch ID prompts and the failure shake. |
| `Folder` | `Folder01Icon` | Icon picker `folder`. |
| `FolderInput` | `FolderInputIcon` | Clip "Stage" to the Shelf. |
| `FolderSearch` | `FolderSearchIcon` | Upgrade notice: show quarantined items in Finder. |
| `Globe` | `Globe02Icon` | Icon picker `globe`. |
| `Hash` | `HashtagIcon` | Icon picker `hash`. |
| `Heart` | `FavouriteIcon` | Icon picker `heart`. |
| `House` | `Home03Icon` | Sidebar "Home". |
| `Image` | `Image02Icon` | Image items, cover pickers. |
| `Inbox` | `InboxIcon` | ⚠ A rounded tray without lucide's notched rim. Tray empty states. |
| `KeyRound` | `KeyRoundIcon` | Icon picker `key`. |
| `Layers` | `Layers01Icon` | Tray lanes, nudge, commit sheet. |
| `LayoutGrid` | `GridViewIcon` | Four rounded squares. Sidebar and Tray "Board". |
| `Link` | `Link02Icon` | Diagonal chain. Link items. |
| `Link2` | `Link05Icon` | Horizontal link. Onboarding card, Summon and Tray link rows. |
| `Lock` | `SquareLock02Icon` | ⚠ Adds a keyhole (Hugeicons' plain `LockIcon` is a different, round glyph). Confidential items. |
| `Mail` | `Mail01Icon` | Icon picker `mail`. |
| `MapPin` | `Location01Icon` | Icon picker `pin`. |
| `Maximize2` | `ArrowExpand01Icon` | Detail photo "expand" chip. |
| `Minus` | `MinusSignIcon` | Cropper zoom out. |
| `MoreHorizontal` | `MoreHorizontalIcon` | "…" buttons on folders, environments, lanes. |
| `Paperclip` | `AttachmentIcon` | New item "file" type. |
| `Pencil` | `Edit03Icon` | Pencil without an underline. Detail edit, lane rename. |
| `Phone` | `Call02Icon` | Handset. Icon picker `phone`. |
| `Plus` | `PlusSignIcon` | New item, new lane, new environment. |
| `Power` | `PowerIcon` | Onboarding "Launch with your Mac". |
| `RefreshCw` | `RefreshCwIcon` | Settings "Check for updates" (spins). |
| `Search` | `Search01Icon` | Summon, palette, board, Tray search. |
| `Settings` | `Settings02Icon` | Eight-tooth gear. Sidebar "Settings". |
| `Shield` | `Shield01Icon` | Icon picker `shield`. |
| `ShieldCheck` | `ShieldCheckIcon` | Settings security rows. |
| `SlidersHorizontal` | `SlidersHorizontalIcon` | Detail "Customize", board filters. |
| `Sparkles` | `SparklesIcon` | Milestone and "Added to your board" toasts. |
| `Star` | `StarIcon` | Favourites. The pinned star is filled gold (`#caa53f`) with no stroke: fill the closed path. |
| `StickyNote` | `StickyNote03Icon` | Folded-corner note. Note items. |
| `Terminal` | `TerminalIcon` | Icon picker `terminal`. |
| `Trash2` | `Delete02Icon` | Bin with two lines, like `trash-2`. Delete actions. |
| `TriangleAlert` | `Alert02Icon` | Upgrade notice: items that couldn't be read. |
| `Upload` | `Upload01Icon` | Backup import. |
| `User` | `UserIcon` | Icon picker `user`. |
| `Wifi` | `Wifi01Icon` | Icon picker `wifi`. |
| `X` | `Cancel01Icon` | Close and remove (13 files). |
| `Zap` | `FlashIcon` | Bolt. Accessibility banner, sidebar quick find, onboarding. |

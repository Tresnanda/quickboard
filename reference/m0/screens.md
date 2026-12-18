# Screens (M0a)

These are Retina 2× PNG stills of quickboard v0.2.5 (commit `0338e0d`) in its only theme, light "Soft Paper". **There is no dark theme in the app** (see
`motion-catalog.md` §1), so the theme axis is density (comfortable and compact) and nothing else. The app ran as a dev build under a
temporary identity, with fake demo data: Environments Personal and Work; Categories Travel, Recipes, Snippets, Documents, Engineering, Design, Clients and Rituals; note, link, code, image and file Items; a Confidential
Item; pinned Items; clipboard history; and staged Tray entries.

- **Window captures** (`screencapture -o -l <id>`) contain the window only, with no OS shadow. The main window is 1600×1200 px (800×600 pt). The Summon panel
  (1400×1080) and the Tray (808×1200) are transparent windows, so their PNGs keep alpha and the drawn card shadow.
- **Screen-region captures** (noted below) show more than one window, or system UI such as the Touch ID dialog, over a neutral #d4d4d8 backdrop.
- To get the 1:1 point coordinates used in the catalog, halve the pixel coordinates.

| file | shows | how to reach |
|---|---|---|
| **Onboarding** | | |
| `screens/onb-01-welcome.png` | Onboarding beat 0 "Hello": logo tile, wordmark, tagline, Get started, progress dots, Skip | Fresh identity (empty WebKit store), launch → shows automatically; or Settings → About → Replay |
| `screens/onb-02-save-empty.png` | Beat 1 "Save your first thing", empty fields, name focused | Beat 0 → Get started |
| `screens/onb-02-save-filled.png` | Beat 1 with name + value typed, live card preview visible, value field focus ring | Type a name and value |
| `screens/onb-03-summon-idle.png` | Beat 2 "Now summon it", ⌥ + Space keycaps idle, Skip for now | Beat 1 → Save it (auto-advances after the stamp) |
| `screens/onb-03-summoned.png` | Beat 2 after summoning: "There it is", summoned card, Got it | Beat 2 → ⌥Space → Esc |
| `screens/onb-03-summoned-composite.png` | Beat 2 with the real Summon panel open over the onboarding window (screen region) | Beat 2 → press ⌥Space |
| `screens/onb-03-summoned-panel.png` | Summon panel alone (window capture, alpha) as opened from onboarding: one item, Recent | Beat 2 → press ⌥Space |
| `screens/onb-04-tray-gotit.png` | Beat 3 settled after the tray closed (Got it) | Beat 3 → ⌥⇧Space twice |
| `screens/onb-04-tray-idle.png` | Beat 3 "One more: the tray", ⌥⇧Space keycaps, Show me instead, Skip for now | Beat 2 → Got it |
| `screens/onb-04-tray-shown.png` | Beat 3 after the tray appeared: "There's your tray" (main window only) | Beat 3 → ⌥⇧Space |
| `screens/onb-05-setup-clip-on.png` | Beat 4 with "Remember what you copy" on (green track, tinted icon chip) | Beat 4 → toggle the third row |
| `screens/onb-05-setup-off.png` | Beat 4 "A couple of quick switches": Accessibility Enable, Launch with your Mac off, Remember what you copy off | Beat 3 → Got it |
| `screens/onb-06-finish.png` | Beat 5 "You're all set": check hero, LoopingCard mid-typing, Open quickboard | Beat 4 → Continue |
| **Main board** | | |
| `screens/brd-01-board-after-onboarding.png` | Board right after onboarding: All environments, 1 item, Uncategorized folder, Accessibility banner (off-centre, BRD Surprise 5a) | Onboarding → Open quickboard |
| `screens/brd-02-accessibility-banner.png` | Same frame, kept as the Accessibility banner reference | Shown while Accessibility isn't granted to the app |
| `screens/brd-03-two-envs.png` | Sidebar with Work (new, code icon, active) + Personal; banner still up | Sidebar + → create "Work" |
| `screens/brd-04-empty-nothing-here.png` | Filtered empty state "Nothing here" (Work env with no items) | Select an environment with no items |
| `screens/brd-05-first-work-item.png` | Work env after the first item: Engineering folder (baked cover), All items list, toast leaving | New item → Add to board |
| `screens/brd-06-personal-folders.png` | Personal home: four folders with baked ShaderGradient covers | Sidebar → Personal |
| `screens/brd-07-folder-hover.png` | Folder card hover (Travel): lift, shadow, … edit button | Hover a folder card |
| `screens/brd-08-inside-folder.png` | Inside the Travel folder: back arrow, title, rows (file, image thumb, link, note) | Click a folder card |
| `screens/brd-09-row-hover.png` | Item row hover: row background, copy + star actions revealed | Hover a row |
| `screens/brd-10-pin-midburst.png` | Pin mid-burst: confetti, row moved to Pinned, "Pinned to favorites" toast | Row star → click (frame ~250ms after) |
| `screens/brd-11-after-pin.png` | Settled after pin: Pinned / Everything else sections | After pinning |
| `screens/brd-12-tray-nudge.png` | Tray nudge pill in the main window ("2 things waiting in your tray" · Review · Add to board) | Stage items in the tray; main window shows the nudge |
| `screens/brd-13-home-all-envs.png` | Home · All environments with seeded data, comfortable density | Sidebar → Home + All environments |
| `screens/brd-14-toast-stack.png` | Three stacked copy toasts + rows in "Copied to clipboard" state | Copy three rows quickly (row copy buttons) |
| `screens/brd-15-confidential-row-hover.png` | Documents folder: confidential row (lock, masked) hovered | Personal → Documents → hover |
| `screens/brd-16-favorites.png` | Favorites view (pinned items for the environment) | Sidebar → Favorites |
| `screens/brd-17-home-compact.png` | Home in compact density (tighter masonry gaps, shorter folder cards) | Settings → Density → Compact |
| `screens/brd-18-home-comfortable.png` | Same view in comfortable density, for comparison | Settings → Density → Comfortable |
| `screens/brd-19-personal-home-retinted.png` | Personal home after giving Documents the rose tint | Folder … → colour → Save changes |
| `screens/brd-20-types-select-open.png` | "All types" Select menu open (All types checked) | Click All types |
| `screens/brd-21-types-select-keyboard.png` | Same menu with a keyboard-highlighted option | Open, then ↓ |
| `screens/brd-22-env-row-hover.png` | Sidebar environment row hovered (… manage button) | Hover an environment row |
| `screens/brd-23-folder-photo-cover.png` | Folder with a cropped photo cover (Documents) | Folder … → Choose image → crop → Use image → Save |
| **Summon panel** | | |
| `screens/sum-01-default.png` | Summon default: empty query, scope chips All/Work/Personal, Recent, row 0 selected ("drag out" hint on a file) | ⌥Space |
| `screens/sum-02-row4-selected.png` | Selection moved to row 4 (image thumbnail row, "drag out" hint) | ⌥Space → ↓↓↓ |
| `screens/sum-03-query-tr.png` | Query "tr": "4 RESULTS" label, filtered rows | Type tr |
| `screens/sum-04-query-trip.png` | Query with no match: NEW section, Save "trip" to board with ⌘↵ | Type trip |
| `screens/sum-05-env-drilled.png` | Drilled into Work: back pill, All active, category chips | Click the Work chip |
| `screens/sum-06-category-active.png` | Category chip active (Engineering) + Recent copies group | Drilled env → click a category |
| `screens/sum-07-confidential-row.png` | Confidential item result (lock icon, paste hint) | Type passport |
| `screens/sum-08-touchid-prompt.png` | Touch ID sheet over the still-visible panel (screen region) | Confidential row → Enter |
| `screens/sum-09-touchid-dialog-only.png` | The system Touch ID dialog alone ("quickboard is trying to Unlock your confidential items") | Same, window capture of the dialog |
| `screens/sum-10-query-cabin.png` | Single result for "cabin" (1 RESULT) | Type cabin |
| `screens/sum-11-query-board-and-clips.png` | Query matching a board item and a clip: board result + RECENT COPIES group | Type deploy (with clipboard history on) |
| `screens/sum-12-no-match-save-new.png` | No-match state with the Save-to-board button | Type a nonsense query |
| **Tray** | | |
| `screens/tray-01-shelf-empty.png` | Tray Shelf empty state "Nothing staged" (window capture, alpha) | ⌥⇧Space with nothing staged |
| `screens/tray-02-clipboard-populated.png` | Clipboard view populated: search, filter chips (All/Links/Text/source app), clip rows with actions, Pause History, Clear | Turn on clipboard history, copy things, Tray → Clipboard |
| `screens/tray-03-clipboard-notice.png` | Clipboard view with the in-panel notice "Staged in Shelf" | Clip row → move-to-Shelf icon |
| `screens/tray-04-shelf-staged.png` | Shelf with 2 staged entries (image + note), lanes All/Unsorted/+, Save all to board | After moving clips to the Shelf |
| `screens/tray-05-lane-input-create.png` | New-lane input open in the lane bar | Shelf → + |
| `screens/tray-06-lane-created.png` | New lane "Trip" active (ink pill + …), "This lane is empty" | Type a name → Enter |
| `screens/tray-07-lane-options-menu.png` | Lane options menu (Rename / Delete) | Active lane → … |
| `screens/tray-08-row-hover.png` | Shelf row hover: checkbox revealed, row background; note the actions on non-hovered rows are visible too (TRY-38) | Hover a staged row |
| `screens/tray-09-row-selected.png` | Row selected: #edeff5 row, ink checkbox, footer "Save 1 to board" + Move | Click a row checkbox |
| `screens/tray-10-move-popover.png` | Footer Move popover (Move to: Trip / Unsorted) | With a selection → Move |
| `screens/tray-11-shelf-open.png` | Shelf as opened by ⌥⇧Space with staged entries | ⌥⇧Space |
| `screens/tray-12-drop-overlay.png` | Mid-drag from the board into the tray: "Drop to Shelf" overlay, OS drag image, dimmed source row (screen region) | Drag an image row from the board over the tray |
| `screens/tray-13-after-drop.png` | Shelf after the drop: new forest-trail.jpg entry | Release over the tray |
| `screens/tray-14-board-mode.png` | Tray Board mode: env picker (Work), category chips, board rows with paste hints, footer hint | Tray → Board |
| `screens/tray-15-clipboard-after-paste.png` | Clipboard view after a clip paste (new entries from the paste round-trip) | Clip row → ↵ |
| `screens/tray-16-board-env-picker.png` | Board-mode environment picker menu open | Tray → Board → env picker |
| **⌘K palette and commit sheet** | | |
| `screens/cmd-01-palette-open.png` | ⌘K palette open: search, rows with icons, row 0 active with "↵ copy" | ⌘K in the main window |
| `screens/cmd-02-palette-query.png` | Palette query "sql": one result | Type sql |
| `screens/cmd-03-palette-no-matches.png` | Palette "No matches" | Type a non-matching query |
| `screens/cmt-01-commit-sheet.png` | Commit sheet "Save to board": env/category fields, staged rows with type pills, Save disabled (empty Category) | Tray → Save all to board |
| **Sheets and modals** | | |
| `screens/sht-confirm-danger.png` | Confirm dialog, danger tone ("Clear all data?") | Settings → Clear… |
| `screens/sht-cropper.png` | Image cropper (folder aspect) at 100% zoom | Folder editor → Choose image → pick a file |
| `screens/sht-detail-confidential-hidden.png` | Detail for a confidential item: masked dots, "Touch ID to reveal" | Click a confidential row |
| `screens/sht-detail-copied.png` | Detail Copy → "Copied" button state + toast | Detail → Copy |
| `screens/sht-detail-customize-popover.png` | Customize popover: colours, icon grid, Move to environment | Detail → sliders button |
| `screens/sht-detail-image.png` | Detail modal for an image item: photo header, meta chips, "File · drag the card…", Drag out | Click an image row |
| `screens/sht-detail-note-pinned.png` | Detail modal for a pinned note: gold star, tinted header, value, Copy | Click a note row |
| `screens/sht-detail-touchid-prompt.png` | Touch ID prompt over the detail modal (screen region) | Detail → Touch ID to reveal |
| `screens/sht-folder-editor.png` | Folder editor: gradient header, name, colours, cover picker, Delete / Save changes | Folder card … button |
| `screens/sht-folder-editor-cover.png` | Folder editor with a photo cover (Replace image + ✕) | Choose image → crop → Use image |
| `screens/sht-folder-editor-rose.png` | Folder editor with the rose tint selected (header re-tinted) | Pick a colour |
| `screens/sht-newenv-empty.png` | New environment modal: gradient header, name field, icon grid, colours, disabled Create | Sidebar Environments + |
| `screens/sht-newenv-filled.png` | Same, filled: name Work, code icon selected, slate colour | Type a name, pick icon + colour |
| `screens/sht-newitem-bottom-colors.png` | New item sheet scrolled to the colour swatches + Add to board | Tab to the end of the form |
| `screens/sht-newitem-code-filled.png` | New item sheet (Code) filled: header shows the name and value, monospace value | Pick Code, fill fields |
| `screens/sht-newitem-confidential-on.png` | Confidential switch on: lock icon in header, masked preview | Toggle Confidential |
| `screens/sht-newitem-file-chosen.png` | File type with a PDF chosen, Category typed | Pick File, choose a PDF |
| `screens/sht-newitem-image-chosen.png` | Image type with a file chosen | Choose a file in the open panel |
| `screens/sht-newitem-image-empty.png` | Image type: "Choose a file…" dashed picker, "No file chosen" | Pick Image |
| `screens/sht-newitem-note-empty.png` | New item sheet (Note): ShaderHeader, type segmented, Label/Value, Environment/Category, Confidential | ⌘N |
| `screens/sht-profile-editor.png` | Profile editor: avatar header, name, status, avatar colours, Choose photo, Save | Sidebar profile card |
| **Settings** | | |
| `screens/set-01-top.png` | Settings top: profile card, stat tiles (16 items / 4 files / 1 confidential), Behavior | Sidebar → Settings |
| `screens/set-02-page2.png` | Settings middle: Density, Reduce motion, Tactile sounds, Clipboard history, Security | Page Down |
| `screens/set-03-density-compact.png` | Same with Density set to Compact | Click Compact |
| `screens/set-04-bottom.png` | Settings bottom: Data & Backup, Updates (0.2.5, Check for updates), About (Replay) | Page Down ×2 |

## Not captured, and why

- **Welcome empty state** ("Welcome to quickboard", no Items at all). It only exists before the first Item, and onboarding's Save beat creates one. A capture would need a second fresh identity that skips onboarding. The look is the same EmptyState component as `brd-04` (BRD-36/37), with the welcome copy.
- **Dark theme.** None exists.
- **Update banner states** (BRD-04..06, SET-12 available/downloading/restart). They need a newer release on the feed, and the test identity checks the real feed.
- **Touch ID failure toast** (rose toast with shaking fingerprint, SUM-46 and GLB-05). It only fires on a failed match, not on Cancel; a cancelled prompt dismisses silently. A failed match needs a real fingerprint attempt, which only the owner can make.
- **Paste landing in another app.** The test binary has no Accessibility permission, so the synthesized ⌘V does nothing. The value still reaches the pasteboard, and the panel and Tray behave as in production.
- **Tooltips.** The app has no custom tooltips; the Radix tooltip primitive is unused. Its hover hints are native `title` attributes.
- **Menus not shot:** the env row "Manage" (…) menu, the Clear-clips menu and the per-row Move menu. Similar menus are captured (`tray-07`, `tray-10`, `tray-16`, `brd-20`).
- **Cards on the board.** `ItemCard` is dead code (BRD Surprise 9); the board renders rows (`ItemRow`) and folder cards only.

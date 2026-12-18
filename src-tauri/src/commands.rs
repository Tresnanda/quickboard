use std::sync::Arc;

use quickboard_core::{
    AppearanceEntry, AppearancePatch, BackupImport, BackupPreview, Category, Clip, CommitEntry,
    Core, Environment, Flags, FlagsPatch, Item, LegacyImport, OwnerKind, Paths, Profile,
    ProfilePatch, QuarantineNotice, RecoveryStatus, Settings, SettingsPatch, TrayEntry,
};
use tauri::State;

use crate::confidential::TouchId;
use crate::pasteboard::MacPasteboard;

// Every command here is a thin wrapper: argument mapping plus Tauri/AppKit work.
// Domain logic, persistence and the Confidential gate live in quickboard-core.
// Core announces every change itself (`core:*` events, see lib.rs), so no
// command broadcasts anything.

/// Run a gated core operation on a blocking worker with the Touch ID
/// authorizer. A confidential item raises the system prompt, which must never
/// freeze the webview / main thread; core releases its store lock while the
/// prompt is up.
async fn gated<T, F>(core: &Arc<Core>, op: F) -> Result<T, String>
where
    T: Send + 'static,
    F: FnOnce(&Core, &TouchId) -> Result<T, String> + Send + 'static,
{
    let core = Arc::clone(core);
    tauri::async_runtime::spawn_blocking(move || op(&core, &TouchId))
        .await
        .map_err(|e| format!("biometric task failed: {e:?}"))?
}

/// Run a core operation that writes the pasteboard on a blocking worker. An
/// image write hops to the main thread while core holds its pasteboard lock,
/// so it must never start on the main thread (where sync commands run).
async fn off_main<T, F>(core: &Arc<Core>, op: F) -> Result<T, String>
where
    T: Send + 'static,
    F: FnOnce(&Core) -> Result<T, String> + Send + 'static,
{
    let core = Arc::clone(core);
    tauri::async_runtime::spawn_blocking(move || op(&core))
        .await
        .map_err(|e| format!("pasteboard task failed: {e:?}"))?
}

fn data_url((mime, bytes): (String, Vec<u8>)) -> String {
    quickboard_core::files::to_data_url(&mime, &bytes)
}

// --- Items -------------------------------------------------------------------

/// Core stores milliseconds since format v2; the IPC payload keeps the v0.2.5
/// shape (seconds) so the React frontend is unchanged.
#[tauri::command]
pub fn list_items(core: State<Arc<Core>>) -> Result<Vec<Item>, String> {
    Ok(core
        .list_items()?
        .into_iter()
        .map(|mut item| {
            item.created_at /= 1000;
            item.updated_at /= 1000;
            item.last_used_at /= 1000;
            item
        })
        .collect())
}

#[tauri::command]
pub fn add_text_item(
    core: State<Arc<Core>>,
    label: String,
    category: String,
    environment: String,
    confidential: bool,
    value: String,
) -> Result<String, String> {
    core.add_text_item(&label, &category, &environment, confidential, &value)
}

#[tauri::command]
pub fn add_file_item(core: State<Arc<Core>>, label: String, category: String,
                     environment: String, confidential: bool, src_path: String) -> Result<String, String> {
    core.add_file_item(&label, &category, &environment, confidential, &src_path)
}

#[tauri::command]
pub fn set_environment(core: State<Arc<Core>>, id: String, environment: String) -> Result<(), String> {
    core.set_environment(&id, &environment)
}

/// Edit an Item. Editing a Confidential item, or clearing its flag, asks for
/// Touch ID first (inside core), so it runs on a blocking worker.
#[tauri::command]
pub async fn update_item(
    core: State<'_, Arc<Core>>,
    id: String,
    label: String,
    category: String,
    environment: String,
    confidential: bool,
    value: Option<String>,
) -> Result<(), String> {
    gated(core.inner(), move |core, auth| {
        core.update_item(&id, &label, &category, &environment, confidential, value.as_deref(), auth)
    })
    .await
}

/// Decrypt a text item's value. Confidential items require a Touch ID unlock
/// first (gated inside core).
#[tauri::command]
pub async fn get_text_value(core: State<'_, Arc<Core>>, id: String) -> Result<String, String> {
    gated(core.inner(), move |core, auth| core.get_text_value(&id, auth)).await
}

#[tauri::command]
pub fn set_pinned(core: State<Arc<Core>>, id: String, pinned: bool) -> Result<(), String> {
    core.set_pinned(&id, pinned)
}

#[tauri::command]
pub fn delete_item(core: State<Arc<Core>>, id: String) -> Result<(), String> {
    core.delete_item(&id)
}

/// Put an Item on the pasteboard (board copy, ⌘C in the panel): a text
/// Item's value or an image file's image. Gated; history skips the write.
#[tauri::command]
pub async fn copy_item(core: State<'_, Arc<Core>>, app: tauri::AppHandle, id: String) -> Result<(), String> {
    let pb = MacPasteboard::new(app);
    gated(core.inner(), move |core, auth| core.copy_item(&id, auth, &pb)).await
}

/// Read any image file the user picked (folder cover, avatar) into a `data:` URL.
#[tauri::command]
pub fn read_image_as_data_url(path: String) -> Result<String, String> {
    quickboard_core::files::read_image_as_data_url(&path)
}

/// Return a file's bytes as a `data:` URL for in-app display (image covers).
/// Confidential files still gate on Touch ID before any bytes leave the vault;
/// the UI only requests covers for non-confidential images, so the prompt is
/// effectively never hit on the board.
#[tauri::command]
pub async fn get_image_data_url(core: State<'_, Arc<Core>>, id: String) -> Result<String, String> {
    gated(core.inner(), move |core, auth| core.image_data_url(&id, auth)).await
}

/// Decrypt a file into the drag temp dir for drag-out. A confidential file
/// requires a Touch ID unlock before it leaves the vault (gated inside core).
/// Release the path with `release_drag_files` when the drag ends.
#[tauri::command]
pub async fn file_to_temp(core: State<'_, Arc<Core>>, id: String) -> Result<String, String> {
    gated(core.inner(), move |core, auth| core.file_to_temp(&id, auth)).await
}

// --- Environments, Categories, appearance -----------------------------------

#[tauri::command]
pub fn list_environments(core: State<Arc<Core>>) -> Result<Vec<Environment>, String> {
    core.list_environments()
}

#[tauri::command]
pub fn list_categories(core: State<Arc<Core>>) -> Result<Vec<Category>, String> {
    core.list_categories()
}

#[tauri::command]
pub fn create_environment(core: State<Arc<Core>>, name: String) -> Result<String, String> {
    core.create_environment(&name)
}

#[tauri::command]
pub fn rename_environment(core: State<Arc<Core>>, id: String, name: String) -> Result<(), String> {
    core.rename_environment(&id, &name)
}

#[tauri::command]
pub fn delete_environment(core: State<Arc<Core>>, id: String, reassign_to: String) -> Result<(), String> {
    core.delete_environment(&id, &reassign_to)
}

#[tauri::command]
pub fn rename_categories(core: State<Arc<Core>>, ids: Vec<String>, name: String) -> Result<(), String> {
    core.rename_categories(&ids, &name)
}

#[tauri::command]
pub fn delete_categories(core: State<Arc<Core>>, ids: Vec<String>) -> Result<(), String> {
    core.delete_categories(&ids)
}

#[tauri::command]
pub fn list_appearance(core: State<Arc<Core>>) -> Result<Vec<AppearanceEntry>, String> {
    core.list_appearance()
}

#[tauri::command]
pub fn set_appearance(core: State<Arc<Core>>, kind: OwnerKind, id: String, patch: AppearancePatch) -> Result<(), String> {
    core.set_appearance(kind, &id, &patch)
}

/// Set (a `data:` URL) or remove (`null`) a cover image; stored as an
/// encrypted blob.
#[tauri::command]
pub fn set_cover(core: State<Arc<Core>>, kind: OwnerKind, id: String, data_url: Option<String>) -> Result<(), String> {
    core.set_cover(kind, &id, data_url.as_deref())
}

#[tauri::command]
pub fn get_cover(core: State<Arc<Core>>, kind: OwnerKind, id: String) -> Result<Option<String>, String> {
    Ok(core.cover(kind, &id)?.map(data_url))
}

// --- Settings, profile, flags, one-time import ------------------------------

#[tauri::command]
pub fn get_settings(core: State<Arc<Core>>) -> Result<Settings, String> {
    core.settings()
}

#[tauri::command]
pub fn update_settings(core: State<Arc<Core>>, patch: SettingsPatch) -> Result<Settings, String> {
    core.update_settings(patch)
}

#[tauri::command]
pub fn get_profile(core: State<Arc<Core>>) -> Result<Profile, String> {
    core.profile()
}

#[tauri::command]
pub fn update_profile(core: State<Arc<Core>>, patch: ProfilePatch) -> Result<Profile, String> {
    core.update_profile(patch)
}

#[tauri::command]
pub fn get_flags(core: State<Arc<Core>>) -> Result<Flags, String> {
    core.flags()
}

#[tauri::command]
pub fn update_flags(core: State<Arc<Core>>, patch: FlagsPatch) -> Result<Flags, String> {
    core.update_flags(patch)
}

/// The main window's one-time import of the old localStorage (a JSON object
/// of raw values by key). Ignored after the first success.
#[tauri::command]
pub fn import_legacy(core: State<Arc<Core>>, json: String) -> Result<LegacyImport, String> {
    core.import_legacy(&json)
}

// --- Clipboard history ------------------------------------------------------

/// Newest first; `capturedAt` in milliseconds.
#[tauri::command]
pub fn list_clips(core: State<Arc<Core>>) -> Result<Vec<Clip>, String> {
    core.list_clips()
}

#[tauri::command]
pub fn remove_clips(core: State<Arc<Core>>, ids: Vec<String>) -> Result<(), String> {
    core.remove_clips(&ids)
}

/// Remove clips captured at or after `since` (ms), or all; returns their ids.
#[tauri::command]
pub fn clear_clips(core: State<Arc<Core>>, since: Option<i64>) -> Result<Vec<String>, String> {
    core.clear_clips(since)
}

#[tauri::command]
pub fn restore_clips(core: State<Arc<Core>>, ids: Vec<String>) -> Result<(), String> {
    core.restore_clips(&ids)
}

#[tauri::command]
pub fn clip_thumbnail(core: State<Arc<Core>>, id: String) -> Result<String, String> {
    core.clip_thumbnail(&id).map(data_url)
}

#[tauri::command]
pub fn clip_image(core: State<Arc<Core>>, id: String) -> Result<String, String> {
    core.clip_image(&id).map(data_url)
}

#[tauri::command]
pub fn clip_to_temp(core: State<Arc<Core>>, id: String) -> Result<String, String> {
    core.clip_to_temp(&id)
}

#[tauri::command]
pub async fn copy_clip(core: State<'_, Arc<Core>>, app: tauri::AppHandle, id: String) -> Result<(), String> {
    let pb = MacPasteboard::new(app);
    off_main(core.inner(), move |core| core.copy_clip(&id, &pb).map(|_| ())).await
}

// --- Tray ---------------------------------------------------------------------

#[tauri::command]
pub fn tray_entries(core: State<Arc<Core>>) -> Result<Vec<TrayEntry>, String> {
    core.tray_entries()
}

#[tauri::command]
pub fn tray_lanes(core: State<Arc<Core>>) -> Result<Vec<String>, String> {
    core.tray_lanes()
}

#[tauri::command]
pub fn tray_add_item(core: State<Arc<Core>>, item_id: String, label: String) -> Result<Option<String>, String> {
    core.tray_add_item(&item_id, &label)
}

#[tauri::command]
pub fn tray_add_text(core: State<Arc<Core>>, label: String, value: String, is_url: bool,
                     lane: Option<String>, transient: bool) -> Result<String, String> {
    core.tray_add_text(&label, &value, is_url, lane.as_deref(), transient)
}

/// Stage bytes dropped onto the Tray (a `data:` URL) as an encrypted file.
#[tauri::command]
pub fn tray_add_data_url(core: State<Arc<Core>>, data_url: String, name: String, label: String,
                         lane: Option<String>) -> Result<String, String> {
    core.tray_add_data_url(&data_url, &name, &label, lane.as_deref())
}

#[tauri::command]
pub fn tray_add_clip(core: State<Arc<Core>>, clip_id: String, lane: Option<String>, transient: bool) -> Result<String, String> {
    core.tray_add_clip(&clip_id, lane.as_deref(), transient)
}

#[tauri::command]
pub fn tray_remove(core: State<Arc<Core>>, ids: Vec<String>) -> Result<(), String> {
    core.tray_remove(&ids)
}

#[tauri::command]
pub fn tray_clear(core: State<Arc<Core>>) -> Result<Vec<String>, String> {
    core.tray_clear()
}

/// Undo a remove/clear: `lanes` (when given) becomes the lane list and
/// `entry_lanes` puts entries back in their lanes.
#[tauri::command]
pub fn tray_restore(core: State<Arc<Core>>, ids: Vec<String>, lanes: Option<Vec<String>>,
                    entry_lanes: Vec<(String, Option<String>)>) -> Result<(), String> {
    core.tray_restore(&ids, lanes.as_deref(), &entry_lanes)
}

#[tauri::command]
pub fn tray_move(core: State<Arc<Core>>, ids: Vec<String>, lane: Option<String>) -> Result<(), String> {
    core.tray_move(&ids, lane.as_deref())
}

#[tauri::command]
pub fn tray_add_lane(core: State<Arc<Core>>, name: String) -> Result<(), String> {
    core.tray_add_lane(&name)
}

#[tauri::command]
pub fn tray_rename_lane(core: State<Arc<Core>>, old: String, new: String) -> Result<(), String> {
    core.tray_rename_lane(&old, &new)
}

#[tauri::command]
pub fn tray_remove_lane(core: State<Arc<Core>>, name: String) -> Result<(), String> {
    core.tray_remove_lane(&name)
}

#[tauri::command]
pub fn tray_discard(core: State<Arc<Core>>, ids: Vec<String>) -> Result<(), String> {
    core.tray_discard(&ids)
}

/// Commit Shelf entries to the board in one transaction; returns Item ids.
#[tauri::command]
pub fn tray_commit(core: State<Arc<Core>>, entries: Vec<CommitEntry>, environment: String,
                   category: String) -> Result<Vec<String>, String> {
    core.tray_commit(&entries, &environment, &category)
}

#[tauri::command]
pub fn tray_image(core: State<Arc<Core>>, id: String) -> Result<String, String> {
    core.tray_image(&id).map(data_url)
}

#[tauri::command]
pub fn tray_file_to_temp(core: State<Arc<Core>>, id: String) -> Result<String, String> {
    core.tray_file_to_temp(&id)
}

/// Delete drag-out temp files once the drag has ended.
#[tauri::command]
pub fn release_drag_files(core: State<Arc<Core>>, paths: Vec<String>) -> u32 {
    core.release_drag_files(&paths)
}

// --- Recovery key, quarantine notice, startup mode ------------------------------

/// How the app started: normally, or without its key (recovery screen).
pub enum Startup {
    Ready,
    /// `Core::open` failed with the recovery error: the keychain has no key
    /// but the data folder has data. Only the recovery commands work.
    Recovery { paths: Paths },
}

#[derive(serde::Serialize)]
pub struct StartupInfo {
    /// "ready" or "recovery".
    mode: &'static str,
}

/// What the main window should render: the board, or the recovery screen.
#[tauri::command]
pub fn startup_state(startup: State<Startup>) -> StartupInfo {
    StartupInfo {
        mode: match startup.inner() {
            Startup::Ready => "ready",
            Startup::Recovery { .. } => "recovery",
        },
    }
}

/// The recovery screen rendered; the fallback dialog isn't needed.
#[tauri::command]
pub fn recovery_screen_shown() {
    crate::RECOVERY_UI_READY.store(true, std::sync::atomic::Ordering::SeqCst);
}

/// Restore the key from a recovery code (recovery mode only). Argon2id is
/// slow, so it runs on a blocking worker. On success the app restarts.
#[tauri::command]
pub async fn restore_recovery_key(startup: State<'_, Startup>, code: String) -> Result<(), String> {
    let Startup::Recovery { paths } = startup.inner() else {
        return Err("Quickboard already has its key.".into());
    };
    let paths = paths.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let code = zeroize::Zeroizing::new(code);
        let keys = crate::keyring_dek::KeyringKeyProvider::new(crate::keyring_dek::SERVICE).map_err(|e| e.to_string())?;
        Core::restore_from_recovery_key(&paths, &keys, &code).map_err(|e| e.to_string())
    })
    .await
    .map_err(|e| format!("recovery task failed: {e:?}"))?
}

#[tauri::command]
pub fn recovery_status(core: State<Arc<Core>>) -> Result<RecoveryStatus, String> {
    core.recovery_status()
}

/// Make (or replace) the recovery key behind Touch ID and return its code
/// for the one-time display.
#[tauri::command]
pub async fn create_recovery_key(core: State<'_, Arc<Core>>) -> Result<String, String> {
    gated(core.inner(), |core, auth| core.create_recovery_key(auth)).await
}

/// The user ticked "I've saved it".
#[tauri::command]
pub fn confirm_recovery_key(core: State<Arc<Core>>) -> Result<RecoveryStatus, String> {
    core.confirm_recovery_key()
}

/// What the upgrade set aside, if the user hasn't been told yet.
#[tauri::command]
pub fn quarantine_notice(core: State<Arc<Core>>) -> Option<QuarantineNotice> {
    core.quarantine_notice()
}

#[tauri::command]
pub fn dismiss_quarantine_notice(core: State<Arc<Core>>) -> Result<(), String> {
    core.dismiss_quarantine_notice()
}

/// Quit for real (the recovery screen's Quit). Everything else hides.
#[tauri::command]
pub fn quit_app(app: tauri::AppHandle) {
    crate::WANTS_QUIT.store(true, std::sync::atomic::Ordering::SeqCst);
    app.exit(0);
}

/// Restart the app: after a recovery restore, and after an update installs.
/// The plugin's relaunch alone is swallowed by the keep-alive exit handler.
#[tauri::command]
pub fn restart_app(app: tauri::AppHandle) {
    crate::WANTS_QUIT.store(true, std::sync::atomic::Ordering::SeqCst);
    app.request_restart();
}

// --- Backup -------------------------------------------------------------------

#[tauri::command]
pub fn export_backup(core: State<Arc<Core>>, path: String, app_version: Option<String>) -> Result<usize, String> {
    core.export_backup(std::path::Path::new(&path), app_version.as_deref())
}

#[tauri::command]
pub fn preview_backup(core: State<Arc<Core>>, path: String) -> Result<BackupPreview, String> {
    core.preview_backup(std::path::Path::new(&path))
}

#[tauri::command]
pub fn import_backup(core: State<Arc<Core>>, path: String) -> Result<BackupImport, String> {
    core.import_backup(std::path::Path::new(&path))
}

/// Phase 1 "Summon anywhere": dismiss the panel and paste the value (already on the
/// clipboard) at the user's cursor in whatever app they were in. Auto-paste needs
/// macOS Accessibility permission; the value is on the clipboard regardless, so ⌘V
/// works as a fallback if the key-synthesis is blocked.
#[cfg(target_os = "macos")]
const MACOS_ANSI_V_KEYCODE: u16 = 0x09;

/// Run `f` on the main thread and wait for its result. Call only from a
/// worker thread (never from the main thread: it would wait on itself).
fn on_main<T: Send + 'static>(app: &tauri::AppHandle, f: impl FnOnce() -> T + Send + 'static) -> Result<T, String> {
    let (tx, rx) = std::sync::mpsc::channel();
    app.run_on_main_thread(move || {
        let _ = tx.send(f());
    })
    .map_err(|e| e.to_string())?;
    rx.recv().map_err(|e| e.to_string())
}

/// Bring the remembered app back and send ⌘V. The waiting happens on a
/// blocking worker; only the AppKit calls (activate, read the frontmost app,
/// synthesize the keystroke) hop to the main thread, one short call each, so
/// the main thread never sleeps and the webviews stay responsive.
async fn paste_at_cursor(app: &tauri::AppHandle) -> Result<(), String> {
    let app = app.clone();
    tauri::async_runtime::spawn_blocking(move || paste_blocking(&app))
        .await
        .map_err(|e| format!("paste task failed: {e:?}"))?
}

fn paste_blocking(app: &tauri::AppHandle) -> Result<(), String> {
    use std::time::{Duration, Instant};
    let start = Instant::now();
    on_main(app, crate::summon::reactivate_prev)?;
    // Two waits are folded together here, and BOTH matter:
    //
    // 1. App activation: if quickboard somehow became the active app, wait
    //    (poll, hard-capped) until the remembered app is frontmost again —
    //    a fixed sleep can't bound Spaces switches or heavy apps. Each check
    //    runs on the main thread, whose run loop is free to deliver the
    //    activation in between (it used to sleep there, which delayed it).
    // 2. Key-window handoff: the summon panel is a NON-ACTIVATING NSPanel,
    //    so the target app usually stays frontmost the entire time — the
    //    poll succeeds instantly — but the panel still holds KEY (keyboard)
    //    status until it finishes hiding. AppKit exposes no cheap signal for
    //    that handoff, so a minimum settle delay is load-bearing: without it
    //    the synthetic ⌘V fires while the panel still owns the keyboard and
    //    the paste is lost. 140ms is the empirically reliable floor.
    const POLL: Duration = Duration::from_millis(20);
    const MAX_WAIT: Duration = Duration::from_millis(400);
    const MIN_SETTLE: Duration = Duration::from_millis(140);
    if let Some(target) = crate::summon::prev_pid() {
        while start.elapsed() < MAX_WAIT {
            if on_main(app, crate::summon::frontmost_pid)? == Some(target) {
                break;
            }
            std::thread::sleep(POLL);
        }
    }
    if let Some(rest) = MIN_SETTLE.checked_sub(start.elapsed()) {
        std::thread::sleep(rest);
    }
    on_main(app, send_cmd_v)?
}

/// Synthesize ⌘V. Main thread only (enigo reads the keyboard layout through
/// Text Input Sources, which must be on the main thread).
fn send_cmd_v() -> Result<(), String> {
    use enigo::{Direction, Enigo, Key, Keyboard, Settings};
    let mut enigo = Enigo::new(&Settings::default()).map_err(|e| e.to_string())?;
    enigo.key(Key::Meta, Direction::Press).map_err(|e| e.to_string())?;
    #[cfg(target_os = "macos")]
    let paste_result = enigo.raw(MACOS_ANSI_V_KEYCODE, Direction::Click).map_err(|e| e.to_string());
    #[cfg(not(target_os = "macos"))]
    let paste_result = enigo.key(Key::Unicode('v'), Direction::Click).map_err(|e| e.to_string());
    let release_result = enigo.key(Key::Meta, Direction::Release).map_err(|e| e.to_string());
    paste_result?;
    release_result?;
    Ok(())
}

/// Hide the panel and send ⌘V to the app it was summoned over.
async fn summon_paste(app: tauri::AppHandle) -> Result<(), String> {
    use tauri::Manager;
    if let Some(win) = app.get_webview_window("summon") {
        let _ = win.hide();
    }
    paste_at_cursor(&app).await
}

/// Paste an Item at the cursor from the panel: its text, or an image file's
/// image (Touch ID first when Confidential), then dismiss and send ⌘V.
#[tauri::command]
pub async fn summon_paste_item(core: State<'_, Arc<Core>>, app: tauri::AppHandle, id: String) -> Result<(), String> {
    let pb = MacPasteboard::new(app.clone());
    gated(core.inner(), move |core, auth| core.copy_item(&id, auth, &pb)).await?;
    summon_paste(app).await
}

/// Paste a clip at the cursor from the panel.
#[tauri::command]
pub async fn summon_paste_clip(core: State<'_, Arc<Core>>, app: tauri::AppHandle, id: String) -> Result<(), String> {
    let pb = MacPasteboard::new(app.clone());
    off_main(core.inner(), move |core| core.copy_clip(&id, &pb)).await?;
    summon_paste(app).await
}

/// Dismiss the panel without pasting (Esc / blur).
#[tauri::command]
pub fn summon_hide(app: tauri::AppHandle) -> Result<(), String> {
    use tauri::Manager;
    if let Some(win) = app.get_webview_window("summon") {
        let _ = win.hide();
    }
    crate::summon::reactivate_prev();
    Ok(())
}

/// Launch-at-login toggle, wired to the OS login item via the autostart plugin.
#[tauri::command]
pub fn set_autostart(app: tauri::AppHandle, enabled: bool) -> Result<(), String> {
    use tauri_plugin_autostart::ManagerExt;
    let m = app.autolaunch();
    if enabled {
        m.enable().map_err(|e| e.to_string())
    } else {
        m.disable().map_err(|e| e.to_string())
    }
}

#[tauri::command]
pub fn get_autostart(app: tauri::AppHandle) -> Result<bool, String> {
    use tauri_plugin_autostart::ManagerExt;
    app.autolaunch().is_enabled().map_err(|e| e.to_string())
}

/// Write a small data-URL image to a temp file for use as a drag preview, so
/// dragging a file item doesn't drag the full-size image around the screen.
#[tauri::command]
pub fn write_drag_icon(core: State<Arc<Core>>, data_url: String) -> Result<String, String> {
    core.write_drag_icon(&data_url)
}

/// Write a tray text entry to a temp .txt file so it can ride along in a mixed
/// (files + text) drag-out as a real file. Lives in the same temp dir the
/// drop-to-save listeners ignore.
#[tauri::command]
pub fn stage_text_file(core: State<Arc<Core>>, label: String, value: String) -> Result<String, String> {
    core.stage_text_file(&label, &value)
}

/// Native multi-item drag — files AND text in a single NSDraggingSession, so each
/// drop target reads whichever representation it understands (Finder → files + a
/// text clipping, a text field → text, a rich editor → both). The drag plugin can
/// only carry one type per drag; this is the both-at-once path for mixed tray
/// selections. Modelled on the `drag` crate's macOS impl, with multiple items.
#[cfg(target_os = "macos")]
mod multi_drag {
    use objc2::rc::Retained;
    use objc2::runtime::{NSObject, NSObjectProtocol, ProtocolObject};
    use objc2::{define_class, msg_send, AnyThread, DefinedClass, MainThreadMarker, MainThreadOnly};
    use objc2_app_kit::{
        NSApplication, NSDraggingContext, NSDraggingItem, NSDraggingSession, NSDraggingSource, NSDragOperation, NSEvent, NSEventModifierFlags, NSEventType, NSImage,
        NSPasteboardItem, NSWindow,
    };
    use objc2_foundation::{NSMutableArray, NSPoint, NSRect, NSSize, NSString, NSURL};

    struct DragSourceIvars {
        app: tauri::AppHandle,
    }

    define_class!(
        #[unsafe(super(NSObject))]
        #[thread_kind = MainThreadOnly]
        #[name = "QuickboardDragSource"]
        #[ivars = DragSourceIvars]
        struct DragSource;

        unsafe impl NSObjectProtocol for DragSource {}

        unsafe impl NSDraggingSource for DragSource {
            #[unsafe(method(draggingSession:sourceOperationMaskForDraggingContext:))]
            unsafe fn operation_mask(&self, _session: &NSDraggingSession, _context: NSDraggingContext) -> NSDragOperation {
                NSDragOperation::Copy
            }

            #[unsafe(method(draggingSession:endedAtPoint:operation:))]
            unsafe fn ended(&self, _session: &NSDraggingSession, _point: NSPoint, _operation: NSDragOperation) {
                use tauri::Emitter;
                let _ = self.ivars().app.emit("drag:end", ());
            }
        }
    );

    impl DragSource {
        fn new(mtm: MainThreadMarker, app: tauri::AppHandle) -> Retained<Self> {
            let this = Self::alloc(mtm).set_ivars(DragSourceIvars { app });
            unsafe { msg_send![super(this), init] }
        }
    }

    pub fn start(window: &tauri::Window, files: Vec<String>, text: Option<String>, icon: String, origin: Option<[f64; 4]>, view_h: f64) -> Result<(), String> {
        use tauri::Manager;
        let mtm = MainThreadMarker::new().ok_or("not on the main thread")?;
        let ns_window_ptr = window.ns_window().map_err(|e| e.to_string())?;
        unsafe {
            let ns_window = &*(ns_window_ptr as *const NSWindow);
            let content_view = ns_window.contentView().ok_or("no content view")?;
            let pos: NSPoint = ns_window.mouseLocationOutsideOfEventStream();

            let img = NSImage::initByReferencingFile(NSImage::alloc(), &NSString::from_str(&icon)).ok_or("could not load drag image")?;
            let size: NSSize = img.size();
            // lift the preview off the source element's centre (content-view points,
            // Y-flipped from the webview's top-left CSS rect); else centre on the cursor
            let (cx, cy) = match origin {
                Some([ox, oy, ow, oh]) => (ox + ow / 2.0, view_h - (oy + oh / 2.0)),
                None => (pos.x, pos.y),
            };
            let rect = NSRect::new(NSPoint::new(cx - size.width / 2.0, cy - size.height / 2.0), size);

            let items = NSMutableArray::new();
            for path in &files {
                let url = NSURL::fileURLWithPath_isDirectory(&NSString::from_str(path), false);
                let di = NSDraggingItem::initWithPasteboardWriter(NSDraggingItem::alloc(), &ProtocolObject::from_retained(url));
                di.setDraggingFrame_contents(rect, Some(&*img));
                items.addObject(&*di);
            }
            if let Some(text) = text {
                let pb_item = NSPasteboardItem::new();
                let _ = pb_item.setString_forType(&NSString::from_str(&text), &NSString::from_str("public.utf8-plain-text"));
                let di = NSDraggingItem::initWithPasteboardWriter(NSDraggingItem::alloc(), &ProtocolObject::from_retained(pb_item));
                di.setDraggingFrame_contents(rect, Some(&*img));
                items.addObject(&*di);
            }

            let app = NSApplication::sharedApplication(mtm);
            let timestamp = app.currentEvent().map(|e| e.timestamp()).unwrap_or(0.0);
            let window_number = ns_window.windowNumber();
            let drag_event = NSEvent::mouseEventWithType_location_modifierFlags_timestamp_windowNumber_context_eventNumber_clickCount_pressure(
                NSEventType::LeftMouseDragged,
                pos,
                NSEventModifierFlags::empty(),
                timestamp,
                window_number,
                None,
                0,
                1,
                1.0,
            )
            .ok_or("could not synthesize drag event")?;

            let source = DragSource::new(mtm, window.app_handle().clone());
            let _ = content_view.beginDraggingSessionWithItems_event_source(&items, &drag_event, &ProtocolObject::<dyn NSDraggingSource>::from_retained(source));
        }
        Ok(())
    }
}

/// Start a native drag carrying both files and text together (mixed tray selections).
#[cfg(target_os = "macos")]
#[tauri::command]
pub async fn start_multi_drag(window: tauri::Window, files: Vec<String>, text: Option<String>, icon: String, origin: Option<[f64; 4]>, view_h: f64) -> Result<(), String> {
    let (tx, rx) = std::sync::mpsc::channel();
    let win = window.clone();
    window
        .run_on_main_thread(move || {
            let _ = tx.send(multi_drag::start(&win, files, text, icon, origin, view_h));
        })
        .map_err(|e| e.to_string())?;
    rx.recv().map_err(|e| e.to_string())?
}

#[cfg(not(target_os = "macos"))]
#[tauri::command]
pub async fn start_multi_drag(_files: Vec<String>, _text: Option<String>, _icon: String, _origin: Option<[f64; 4]>, _view_h: f64) -> Result<(), String> {
    Err("native drag is only supported on macOS".into())
}

/// Show the floating tray window (positioned top-right of the cursor's screen),
/// without activating the app.
#[tauri::command]
pub fn show_tray(app: tauri::AppHandle) -> Result<(), String> {
    use tauri::Manager;
    crate::summon::capture_frontmost();
    if let Some(win) = app.get_webview_window("tray") {
        let was_visible = win.is_visible().unwrap_or(false);
        let w = win.clone();
        let _ = app.run_on_main_thread(move || {
            use tauri::Emitter;
            crate::summon::position_tray(&w);
            let _ = w.show();
            crate::summon::order_front(&w);
            // replay the entrance only when it was actually hidden. App-global (not
            // window-scoped) so the onboarding in the main window can react too —
            // same pattern as `summon:open`.
            if !was_visible {
                let _ = w.app_handle().emit("tray:open", ());
            }
        });
    }
    Ok(())
}

/// From the tray: bring the board window forward and ask it to open the "Save to
/// board" modal for the staged items, then hide the tray so the modal is unobscured.
/// (The tray is a separate webview, so the commit + board refresh must happen there.)
#[derive(Clone, serde::Serialize)]
struct CommitRequest {
    ids: Vec<String>,
    category: String,
}

#[tauri::command]
pub fn open_commit(app: tauri::AppHandle, ids: Vec<String>, category: String) -> Result<(), String> {
    use tauri::{Emitter, Manager};
    if let Some(win) = app.get_webview_window("main") {
        let _ = win.unminimize();
        let _ = win.show();
        let _ = win.set_focus();
        // carry the tray's selection (empty = all staged) + a category to pre-fill
        let _ = win.emit("board:commit-tray", CommitRequest { ids, category });
    }
    if let Some(tray) = app.get_webview_window("tray") {
        let _ = tray.hide();
    }
    Ok(())
}

#[tauri::command]
pub fn hide_tray(app: tauri::AppHandle) -> Result<(), String> {
    use tauri::Manager;
    if let Some(win) = app.get_webview_window("tray") {
        let _ = win.hide();
    }
    Ok(())
}

/// Paste a Shelf text entry at the cursor. Browser clipboard writes can fail
/// from the non-key tray panel, so this path stays native.
#[tauri::command]
pub async fn tray_paste_entry(core: State<'_, Arc<Core>>, app: tauri::AppHandle, id: String) -> Result<(), String> {
    let pb = MacPasteboard::new(app.clone());
    gated(core.inner(), move |core, auth| core.copy_tray_entry(&id, auth, &pb)).await?;
    paste_at_cursor(&app).await
}

/// Paste a board Item's text at the cursor from the Tray (Touch ID first when
/// Confidential).
#[tauri::command]
pub async fn tray_paste_item(core: State<'_, Arc<Core>>, app: tauri::AppHandle, id: String) -> Result<(), String> {
    let pb = MacPasteboard::new(app.clone());
    gated(core.inner(), move |core, auth| core.copy_item(&id, auth, &pb)).await?;
    paste_at_cursor(&app).await
}

/// Paste a clip at the cursor from the Tray; an image hides the Tray first.
#[tauri::command]
pub async fn tray_paste_clip(core: State<'_, Arc<Core>>, app: tauri::AppHandle, id: String) -> Result<(), String> {
    use tauri::Manager;
    let pb = MacPasteboard::new(app.clone());
    let kind = off_main(core.inner(), move |core| core.copy_clip(&id, &pb)).await?;
    if kind == quickboard_core::ClipKind::Image {
        if let Some(win) = app.get_webview_window("tray") {
            let _ = win.hide();
        }
    }
    paste_at_cursor(&app).await
}

/// Whether quickboard has macOS Accessibility permission — required for the
/// synthesized ⌘V (auto-paste). Without it ⌥Space still copies, but won't paste.
#[cfg(target_os = "macos")]
#[tauri::command]
pub fn accessibility_trusted() -> bool {
    #[link(name = "ApplicationServices", kind = "framework")]
    extern "C" {
        fn AXIsProcessTrusted() -> bool;
    }
    unsafe { AXIsProcessTrusted() }
}

#[cfg(not(target_os = "macos"))]
#[tauri::command]
pub fn accessibility_trusted() -> bool {
    true
}

/// Open System Settings → Privacy & Security → Accessibility.
#[tauri::command]
pub fn open_accessibility_settings() {
    #[cfg(target_os = "macos")]
    {
        let _ = std::process::Command::new("open")
            .arg("x-apple.systempreferences:com.apple.preference.security?Privacy_Accessibility")
            .spawn();
    }
}

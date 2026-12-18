use std::sync::Arc;

use quickboard_core::{Core, Item};
use tauri::State;

use crate::confidential::TouchId;

// Every command here is a thin wrapper: argument mapping plus Tauri/AppKit work.
// Domain logic, persistence and the Confidential gate live in quickboard-core.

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

/// Core stores milliseconds since format v2; the IPC payload keeps the v0.2.5
/// shape (seconds) so the React frontend and its backups are unchanged.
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
pub fn list_environments(core: State<Arc<Core>>) -> Result<Vec<String>, String> {
    core.list_environments()
}

#[tauri::command]
pub fn set_environment(core: State<Arc<Core>>, id: String, environment: String) -> Result<(), String> {
    core.set_environment(&id, &environment)
}

#[tauri::command]
pub fn update_item(
    core: State<Arc<Core>>,
    id: String,
    label: String,
    category: String,
    environment: String,
    confidential: bool,
    value: Option<String>,
) -> Result<(), String> {
    core.update_item(&id, &label, &category, &environment, confidential, value.as_deref())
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

#[tauri::command]
pub fn list_categories(core: State<Arc<Core>>) -> Result<Vec<String>, String> {
    core.list_categories()
}

/// Persist the clipboard-history buffer, encrypted under the DEK. Callable from
/// any window (writes originate from main/summon/tray).
#[tauri::command]
pub fn clip_history_save(core: State<Arc<Core>>, json: String) -> Result<(), String> {
    core.save_clip_history(&json)
}

/// Load + decrypt the clipboard-history buffer (JSON array; `"[]"` when absent).
#[tauri::command]
pub fn clip_history_load(core: State<Arc<Core>>) -> Result<String, String> {
    core.load_clip_history()
}

#[tauri::command]
pub fn add_file_item(core: State<Arc<Core>>, label: String, category: String,
                     environment: String, confidential: bool, src_path: String) -> Result<String, String> {
    core.add_file_item(&label, &category, &environment, confidential, &src_path)
}

/// Read any image file the user picked (folder cover) into a `data:` URL.
#[tauri::command]
pub fn read_image_as_data_url(path: String) -> Result<String, String> {
    quickboard_core::files::read_image_as_data_url(&path)
}

#[tauri::command]
pub fn rename_category(core: State<Arc<Core>>, old: String, new: String, environment: Option<String>) -> Result<(), String> {
    core.rename_category(&old, &new, environment.as_deref())
}

#[tauri::command]
pub fn delete_category(core: State<Arc<Core>>, category: String, environment: Option<String>) -> Result<(), String> {
    core.delete_category(&category, environment.as_deref())
}

#[tauri::command]
pub fn rename_environment(core: State<Arc<Core>>, old: String, new: String) -> Result<(), String> {
    core.rename_environment(&old, &new)
}

#[tauri::command]
pub fn delete_environment(core: State<Arc<Core>>, environment: String, reassign_to: String) -> Result<(), String> {
    core.delete_environment(&environment, &reassign_to)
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
#[tauri::command]
pub async fn file_to_temp(core: State<'_, Arc<Core>>, id: String) -> Result<String, String> {
    gated(core.inner(), move |core, auth| core.file_to_temp(&id, auth)).await
}

/// Phase 1 "Summon anywhere": dismiss the panel and paste the value (already on the
/// clipboard) at the user's cursor in whatever app they were in. Auto-paste needs
/// macOS Accessibility permission; the value is on the clipboard regardless, so ⌘V
/// works as a fallback if the key-synthesis is blocked.
#[cfg(target_os = "macos")]
const MACOS_ANSI_V_KEYCODE: u16 = 0x09;

fn paste_at_cursor(app: &tauri::AppHandle) -> Result<(), String> {
    let (tx, rx) = std::sync::mpsc::channel();
    app.run_on_main_thread(move || {
        let result = (|| {
            crate::summon::reactivate_prev();
            // Two waits are folded together here, and BOTH matter:
            //
            // 1. App activation: if quickboard somehow became the active app, wait
            //    (poll, hard-capped) until the remembered app is frontmost again —
            //    a fixed sleep can't bound Spaces switches or heavy apps.
            // 2. Key-window handoff: the summon panel is a NON-ACTIVATING NSPanel,
            //    so the target app usually stays frontmost the entire time — the
            //    poll succeeds instantly — but the panel still holds KEY (keyboard)
            //    status until it finishes hiding. AppKit exposes no cheap signal for
            //    that handoff, so a minimum settle delay is load-bearing: without it
            //    the synthetic ⌘V fires while the panel still owns the keyboard and
            //    the paste is lost. 140ms is the empirically reliable floor.
            let start = std::time::Instant::now();
            if let Some(target) = crate::summon::prev_pid() {
                for _ in 0..20 {
                    if crate::summon::frontmost_pid() == Some(target) {
                        break;
                    }
                    std::thread::sleep(std::time::Duration::from_millis(20));
                }
            }
            const MIN_SETTLE: std::time::Duration = std::time::Duration::from_millis(140);
            if let Some(rest) = MIN_SETTLE.checked_sub(start.elapsed()) {
                std::thread::sleep(rest);
            }

            use enigo::{Direction, Enigo, Key, Keyboard, Settings};
            let mut enigo = Enigo::new(&Settings::default()).map_err(|e| e.to_string())?;
            enigo.key(Key::Meta, Direction::Press).map_err(|e| e.to_string())?;
            let paste_result = enigo.raw(MACOS_ANSI_V_KEYCODE, Direction::Click).map_err(|e| e.to_string());
            let release_result = enigo.key(Key::Meta, Direction::Release).map_err(|e| e.to_string());
            paste_result?;
            release_result?;
            Ok(())
        })();
        let _ = tx.send(result);
    })
    .map_err(|e| e.to_string())?;
    rx.recv().map_err(|e| e.to_string())?
}

#[tauri::command]
pub fn summon_paste(app: tauri::AppHandle) -> Result<(), String> {
    use tauri::Manager;
    if let Some(win) = app.get_webview_window("summon") {
        let _ = win.hide();
    }
    paste_at_cursor(&app)
}

#[tauri::command]
pub async fn summon_paste_image(core: State<'_, Arc<Core>>, app: tauri::AppHandle, id: String) -> Result<(), String> {
    // Gated inside core: a confidential image needs Touch ID before it's read.
    let bytes = gated(core.inner(), move |core, auth| core.read_image(&id, auth)).await?;

    #[cfg(target_os = "macos")]
    {
        let (tx, rx) = std::sync::mpsc::channel();
        app.run_on_main_thread(move || {
            use objc2::AnyThread;
            use objc2_app_kit::{NSImage, NSPasteboard, NSPasteboardTypeTIFF};
            use objc2_foundation::NSData;

            let result = (|| {
                let data = NSData::from_vec(bytes);
                let image = NSImage::initWithData(NSImage::alloc(), &data)
                    .ok_or_else(|| "failed to decode image".to_string())?;
                let tiff = image.TIFFRepresentation()
                    .ok_or_else(|| "failed to encode image for pasteboard".to_string())?;
                let pb = NSPasteboard::generalPasteboard();
                pb.clearContents();
                let tiff_type = unsafe { NSPasteboardTypeTIFF };
                if !pb.setData_forType(Some(&tiff), tiff_type) {
                    return Err("failed to write pasteboard".to_string());
                }
                Ok(())
            })();
            let _ = tx.send(result);
        })
        .map_err(|e| e.to_string())?;
        rx.recv().map_err(|e| e.to_string())??;
    }

    #[cfg(not(target_os = "macos"))]
    {
        let _ = bytes;
        return Err("image paste is only supported on macOS".to_string());
    }

    summon_paste(app)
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

/// Write a blob dropped into the webview to the durable staged dir so it can be
/// staged on the tray like any other file. A browser image drag carries bytes (a
/// `data:` URL), not a path — and with native drag-drop disabled on the tray,
/// Finder files arrive as bytes too.
#[tauri::command]
pub fn stage_blob_file(core: State<Arc<Core>>, data_url: String, name: String) -> Result<String, String> {
    core.stage_blob_file(&data_url, &name)
}

/// Copy an already-written file (a Clipboard-lane image lives in the ephemeral clip
/// temp dir) into the durable staged dir, so a Shelf entry that references it
/// survives temp reaping. `mime` backfills an extension when `name` has none.
#[tauri::command]
pub fn persist_staged_file(core: State<Arc<Core>>, path: String, name: String, mime: Option<String>) -> Result<String, String> {
    core.persist_staged_file(&path, &name, mime.as_deref())
}

/// Return the subset of `paths` that still exist on disk — lets the tray prune
/// entries whose staged bytes were already reaped (they're unrecoverable).
#[tauri::command]
pub fn existing_paths(paths: Vec<String>) -> Vec<String> {
    quickboard_core::staging::existing_paths(paths)
}

/// Delete staged files no longer referenced by the tray. Run on startup.
#[tauri::command]
pub fn sweep_staged_files(core: State<Arc<Core>>, keep: Vec<String>) -> Result<u32, String> {
    Ok(core.sweep_staged_files(keep))
}

/// Delete plaintext temp files (drag-out decrypts, clipboard captures) no
/// longer referenced by the tray/clipboard. Run on startup.
#[tauri::command]
pub fn sweep_temp_files(core: State<Arc<Core>>, keep: Vec<String>) -> Result<u32, String> {
    Ok(core.sweep_temp_files(keep))
}

/// Whether the clipboard-history watcher captures copies. The poll thread runs
/// always but only reads + emits when this is on (toggled by the opt-in setting),
/// so a disabled history never even reads the pasteboard contents.
pub static CLIP_WATCH: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

#[tauri::command]
pub fn set_clipboard_watch(enabled: bool) {
    CLIP_WATCH.store(enabled, std::sync::atomic::Ordering::Relaxed);
}

/// Background pasteboard poll for the Clipboard lane. Emits `clipboard:new`
/// { value, isUrl, sourceApp } for each fresh copy while enabled — skipping password-manager
/// / transient copies and whatever was already on the clipboard at launch.
#[cfg(target_os = "macos")]
pub fn start_clipboard_watch(app: tauri::AppHandle) {
    use objc2_app_kit::{NSPasteboard, NSPasteboardTypeString, NSWorkspace};
    use std::sync::atomic::Ordering;
    use tauri::Emitter;
    fn frontmost_app_name() -> Option<String> {
        NSWorkspace::sharedWorkspace()
            .frontmostApplication()
            .and_then(|front| front.localizedName())
            .map(|name| name.to_string())
            .filter(|name| !name.trim().is_empty())
    }
    std::thread::spawn(move || {
        let mut last: isize = -1;
        let mut last_frontmost_app = frontmost_app_name();
        loop {
            std::thread::sleep(std::time::Duration::from_millis(600));
            // While history is off (the default) the thread stays fully idle — no
            // AppKit frontmost query, no pasteboard read. Forgetting `last` means the
            // first poll after re-enable is treated as "pre-existing" and skipped.
            if !CLIP_WATCH.load(Ordering::Relaxed) {
                last = -1;
                continue;
            }
            let current_frontmost_app = frontmost_app_name();
            // ponytail: stable-app heuristic; omit source if the user switched apps between polls.
            let source_app = if current_frontmost_app == last_frontmost_app { current_frontmost_app.clone() } else { None };
            last_frontmost_app = current_frontmost_app;
            let pb = NSPasteboard::generalPasteboard();
            let cc = pb.changeCount();
            if cc == last {
                continue;
            }
            let first = last == -1;
            last = cc;
            // skip the pre-existing clipboard (fresh enable or thread start)
            if first {
                continue;
            }
            // skip password-manager / transient / auto-generated copies
            let mut concealed = false;
            if let Some(types) = pb.types() {
                let n = types.count();
                for i in 0..n {
                    let s = types.objectAtIndex(i).to_string();
                    if quickboard_core::clipboard::is_concealed_type(&s) {
                        concealed = true;
                        break;
                    }
                }
            }
            if concealed {
                continue;
            }
            // Prefer text; fall back to image data (screenshots, "Copy Image", etc.)
            let string_type = unsafe { NSPasteboardTypeString };
            if let Some(text) = pb.stringForType(string_type) {
                let value = text.to_string();
                let trimmed = value.trim();
                if !trimmed.is_empty() {
                    let is_url = quickboard_core::clipboard::is_url(trimmed);
                    let _ = app.emit("clipboard:new", serde_json::json!({ "kind": "text", "value": value, "isUrl": is_url, "sourceApp": source_app }));
                    continue;
                }
            }
            if let Some(path) = capture_clipboard_image(&app, &pb) {
                let _ = app.emit("clipboard:new", serde_json::json!({ "kind": "image", "path": path, "sourceApp": source_app }));
            }
        }
    });
}

/// Pull image data off the pasteboard, transcode to PNG, and stash it in a fresh
/// temp subdir. Returns the file path the Clipboard lane references for
/// preview/paste/stage/drag. PNG preferred; a TIFF-only pasteboard is transcoded.
#[cfg(target_os = "macos")]
fn capture_clipboard_image(app: &tauri::AppHandle, pb: &objc2_app_kit::NSPasteboard) -> Option<String> {
    use objc2_app_kit::{NSBitmapImageFileType, NSBitmapImageRep, NSPasteboardTypePNG, NSPasteboardTypeTIFF};
    use objc2_foundation::NSDictionary;
    use tauri::Manager;

    let png_type = unsafe { NSPasteboardTypePNG };
    let png_bytes: Vec<u8> = if let Some(data) = pb.dataForType(png_type) {
        data.to_vec()
    } else {
        let tiff_type = unsafe { NSPasteboardTypeTIFF };
        let tiff = pb.dataForType(tiff_type)?;
        let rep = NSBitmapImageRep::imageRepWithData(&tiff)?;
        let props = NSDictionary::new();
        let png = unsafe { rep.representationUsingType_properties(NSBitmapImageFileType::PNG, &props) }?;
        png.to_vec()
    };
    if png_bytes.is_empty() {
        return None;
    }

    // Core writes it to <temp>/quickboard-clip/<stamp:x>/clip.png.
    let core = app.try_state::<std::sync::Arc<quickboard_core::Core>>()?;
    core.write_clip_capture(&png_bytes).ok()
}

#[cfg(not(target_os = "macos"))]
pub fn start_clipboard_watch(_app: tauri::AppHandle) {}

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

/// Put the value on the pasteboard, then paste it at the cursor. Browser clipboard
/// writes can fail from the non-key tray panel, so this path stays native.
#[tauri::command]
pub fn tray_paste(app: tauri::AppHandle, value: String) -> Result<(), String> {
    #[cfg(target_os = "macos")]
    {
        use objc2_app_kit::{NSPasteboard, NSPasteboardTypeString};
        use objc2_foundation::NSString;
        let pb = NSPasteboard::generalPasteboard();
        pb.clearContents();
        let string_type = unsafe { NSPasteboardTypeString };
        if !pb.setString_forType(&NSString::from_str(&value), string_type) {
            return Err("failed to write pasteboard".to_string());
        }
    }
    paste_at_cursor(&app)
}

/// Decode image bytes and write them to the general pasteboard as TIFF, on the main
/// thread (AppKit image work). Shared by the tray + summon image-paste commands.
#[cfg(target_os = "macos")]
fn put_image_on_pasteboard(app: &tauri::AppHandle, bytes: Vec<u8>) -> Result<(), String> {
    let (tx, rx) = std::sync::mpsc::channel();
    app.run_on_main_thread(move || {
        use objc2::AnyThread;
        use objc2_app_kit::{NSImage, NSPasteboard, NSPasteboardTypeTIFF};
        use objc2_foundation::NSData;
        let result = (|| {
            let data = NSData::from_vec(bytes);
            let image = NSImage::initWithData(NSImage::alloc(), &data).ok_or_else(|| "failed to decode image".to_string())?;
            let tiff = image.TIFFRepresentation().ok_or_else(|| "failed to encode image for pasteboard".to_string())?;
            let pb = NSPasteboard::generalPasteboard();
            pb.clearContents();
            let tiff_type = unsafe { NSPasteboardTypeTIFF };
            if !pb.setData_forType(Some(&tiff), tiff_type) {
                return Err("failed to write pasteboard".to_string());
            }
            Ok(())
        })();
        let _ = tx.send(result);
    })
    .map_err(|e| e.to_string())?;
    rx.recv().map_err(|e| e.to_string())?
}

/// Put a Clipboard-lane image (by temp-file path) on the pasteboard, then paste it
/// at the cursor — the image twin of `tray_paste`.
#[tauri::command]
pub fn tray_paste_image(app: tauri::AppHandle, path: String) -> Result<(), String> {
    #[cfg(target_os = "macos")]
    {
        use tauri::Manager;
        let bytes = std::fs::read(&path).map_err(|e| e.to_string())?;
        put_image_on_pasteboard(&app, bytes)?;
        if let Some(win) = app.get_webview_window("tray") {
            let _ = win.hide();
        }
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = path;
        return Err("image paste is only supported on macOS".to_string());
    }
    paste_at_cursor(&app)
}

/// Summon-panel twin of `tray_paste_image`: write the image, then paste + dismiss.
#[tauri::command]
pub fn summon_paste_image_path(app: tauri::AppHandle, path: String) -> Result<(), String> {
    #[cfg(target_os = "macos")]
    {
        let bytes = std::fs::read(&path).map_err(|e| e.to_string())?;
        put_image_on_pasteboard(&app, bytes)?;
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = path;
        return Err("image paste is only supported on macOS".to_string());
    }
    summon_paste(app)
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

/// Write a UTF-8 text file to a user-chosen path (backup export).
/// Path comes from the OS save dialog — same trust level as other path-taking commands.
#[tauri::command]
pub fn save_text_file(path: String, contents: String) -> Result<(), String> {
    quickboard_core::files::save_text_file(&path, &contents)
}

/// Read a UTF-8 text file from a user-chosen path (backup import).
#[tauri::command]
pub fn read_text_file(path: String) -> Result<String, String> {
    quickboard_core::files::read_text_file(&path)
}

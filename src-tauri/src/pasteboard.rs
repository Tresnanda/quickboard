// The macOS `Pasteboard` (NSPasteboard) core drives, and the background
// clipboard-history watcher. Every pasteboard write Quickboard makes goes
// through `Core::write_*_to_pasteboard` with this type, so core can record
// the resulting change count and the watcher skips it (no value is kept).

use std::sync::Arc;

use quickboard_core::platform::{Capture, ChangeCount, Pasteboard, PasteboardError};
use quickboard_core::Core;

/// The general pasteboard. Image writes hop to the main thread (AppKit image
/// decoding); everything else is safe from any thread.
pub struct MacPasteboard {
    #[cfg_attr(not(target_os = "macos"), allow(dead_code))]
    app: tauri::AppHandle,
}

impl MacPasteboard {
    pub fn new(app: tauri::AppHandle) -> Self {
        Self { app }
    }
}

#[cfg(target_os = "macos")]
impl Pasteboard for MacPasteboard {
    fn write_text(&self, text: &str) -> Result<ChangeCount, PasteboardError> {
        use objc2_app_kit::{NSPasteboard, NSPasteboardTypeString};
        use objc2_foundation::NSString;
        let pb = NSPasteboard::generalPasteboard();
        pb.clearContents();
        let string_type = unsafe { NSPasteboardTypeString };
        if !pb.setString_forType(&NSString::from_str(text), string_type) {
            return Err(PasteboardError("failed to write pasteboard".into()));
        }
        Ok(pb.changeCount() as ChangeCount)
    }

    fn write_image(&self, bytes: &[u8]) -> Result<ChangeCount, PasteboardError> {
        let bytes = bytes.to_vec();
        let (tx, rx) = std::sync::mpsc::channel();
        self.app
            .run_on_main_thread(move || {
                use objc2::AnyThread;
                use objc2_app_kit::{NSImage, NSPasteboard, NSPasteboardTypeTIFF};
                use objc2_foundation::NSData;
                let result = (|| {
                    let data = NSData::from_vec(bytes);
                    let image = NSImage::initWithData(NSImage::alloc(), &data)
                        .ok_or_else(|| "failed to decode image".to_string())?;
                    let tiff = image
                        .TIFFRepresentation()
                        .ok_or_else(|| "failed to encode image for pasteboard".to_string())?;
                    let pb = NSPasteboard::generalPasteboard();
                    pb.clearContents();
                    let tiff_type = unsafe { NSPasteboardTypeTIFF };
                    if !pb.setData_forType(Some(&tiff), tiff_type) {
                        return Err("failed to write pasteboard".to_string());
                    }
                    Ok(pb.changeCount() as ChangeCount)
                })();
                let _ = tx.send(result);
            })
            .map_err(|e| PasteboardError(e.to_string()))?;
        rx.recv()
            .map_err(|e| PasteboardError(e.to_string()))?
            .map_err(PasteboardError)
    }

    fn change_count(&self) -> ChangeCount {
        objc2_app_kit::NSPasteboard::generalPasteboard().changeCount() as ChangeCount
    }

    fn offered_types(&self) -> Vec<String> {
        let pb = objc2_app_kit::NSPasteboard::generalPasteboard();
        let mut out = Vec::new();
        if let Some(types) = pb.types() {
            for i in 0..types.count() {
                out.push(types.objectAtIndex(i).to_string());
            }
        }
        out
    }

    /// Text first; otherwise image data (screenshots, "Copy Image"),
    /// transcoded to PNG when the pasteboard only has TIFF.
    fn read(&self) -> Option<Capture> {
        use objc2_app_kit::{
            NSBitmapImageFileType, NSBitmapImageRep, NSPasteboard, NSPasteboardTypePNG,
            NSPasteboardTypeString, NSPasteboardTypeTIFF,
        };
        use objc2_foundation::NSDictionary;
        let pb = NSPasteboard::generalPasteboard();
        let string_type = unsafe { NSPasteboardTypeString };
        if let Some(text) = pb.stringForType(string_type) {
            let value = text.to_string();
            if !value.trim().is_empty() {
                return Some(Capture::Text(value));
            }
        }
        let png_type = unsafe { NSPasteboardTypePNG };
        let png: Vec<u8> = if let Some(data) = pb.dataForType(png_type) {
            data.to_vec()
        } else {
            let tiff_type = unsafe { NSPasteboardTypeTIFF };
            let tiff = pb.dataForType(tiff_type)?;
            let rep = NSBitmapImageRep::imageRepWithData(&tiff)?;
            let props = NSDictionary::new();
            let png = unsafe { rep.representationUsingType_properties(NSBitmapImageFileType::PNG, &props) }?;
            png.to_vec()
        };
        (!png.is_empty()).then_some(Capture::ImagePng(png))
    }
}

#[cfg(not(target_os = "macos"))]
impl Pasteboard for MacPasteboard {
    fn write_text(&self, _text: &str) -> Result<ChangeCount, PasteboardError> {
        Err(PasteboardError("the pasteboard is only supported on macOS".into()))
    }
    fn write_image(&self, _bytes: &[u8]) -> Result<ChangeCount, PasteboardError> {
        Err(PasteboardError("the pasteboard is only supported on macOS".into()))
    }
    fn change_count(&self) -> ChangeCount {
        0
    }
    fn offered_types(&self) -> Vec<String> {
        Vec::new()
    }
    fn read(&self) -> Option<Capture> {
        None
    }
}

/// Background pasteboard poll for the Clipboard lane: every 600 ms, while
/// history is on, hand the pasteboard to `Core::poll_clipboard` (which skips
/// Quickboard's own writes, concealed copies and repeats, and emits
/// `core:clips`). While history is off the thread stays fully idle: no
/// frontmost-app query, no pasteboard read.
#[cfg(target_os = "macos")]
pub fn start_clipboard_watch(app: tauri::AppHandle, core: Arc<Core>) {
    use objc2_app_kit::NSWorkspace;
    fn frontmost_app_name() -> Option<String> {
        NSWorkspace::sharedWorkspace()
            .frontmostApplication()
            .and_then(|front| front.localizedName())
            .map(|name| name.to_string())
            .filter(|name| !name.trim().is_empty())
    }
    let pb = MacPasteboard::new(app);
    std::thread::spawn(move || {
        let mut last_frontmost_app = frontmost_app_name();
        loop {
            std::thread::sleep(std::time::Duration::from_millis(600));
            if !core.clipboard_history_enabled() {
                // Let core forget its last change count, so re-enabling
                // treats what's on the pasteboard then as pre-existing.
                let _ = core.poll_clipboard(&pb, None);
                continue;
            }
            let current = frontmost_app_name();
            // Stable-app heuristic: omit the source if the user switched apps
            // between polls.
            let source_app = if current == last_frontmost_app { current.clone() } else { None };
            last_frontmost_app = current;
            if let Err(e) = core.poll_clipboard(&pb, source_app.as_deref()) {
                eprintln!("quickboard: clipboard history: {e}");
            }
        }
    });
}

#[cfg(not(target_os = "macos"))]
pub fn start_clipboard_watch(_app: tauri::AppHandle, _core: Arc<Core>) {}

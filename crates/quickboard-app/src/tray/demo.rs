//! The Tray reference content (`reference/m0/screens/tray-*`): debug builds' `--demo` with
//! `QUICKBOARD_DEMO=tray` replaces the demo's clips and Shelf with what the M0 captures show,
//! seven clips copied in "quickboard-m0ref" and two of them staged, Clipboard history on and
//! Work as the default environment. The Summon references keep the default demo. The image is
//! a crop of the reference's own thumbnail.

use std::sync::Mutex;

use quickboard_core::platform::{Capture, ChangeCount, Pasteboard, PasteboardError};
use quickboard_core::{ClipKind, Core, SettingsPatch};

/// The app every reference clip came from.
pub const SOURCE: &str = "quickboard-m0ref";

const PASTED_IMAGE: &[u8] = include_bytes!("../../assets/demo/pasted-image-1.png");

/// Whether `QUICKBOARD_DEMO=tray` asks for the Tray reference content.
pub fn wanted() -> bool {
    cfg!(debug_assertions) && std::env::var("QUICKBOARD_DEMO").as_deref() == Ok("tray")
}

/// The clips, oldest first (the Clipboard view lists them newest first).
fn clips() -> [Capture; 7] {
    [
        Capture::Text("ssh deploy@staging.example.com".into()),
        Capture::Text("https://docs.example.com/onboarding".into()),
        Capture::Text("Meeting moved to Thursday 3pm".into()),
        Capture::Text("#7a68c0".into()),
        Capture::Text("npm run test -- --watch".into()),
        Capture::ImagePng(PASTED_IMAGE.to_vec()),
        Capture::Text("Remember: invoices go out on the 1st.".into()),
    ]
}

/// Swap the demo's clips and Shelf for the reference's.
pub fn seed(core: &Core) -> Result<(), String> {
    core.tray_clear()?;
    core.clear_clips(None)?;
    core.update_settings(SettingsPatch {
        clipboard_history: Some(true),
        // The board was on Work when the commit sheet was captured (cmt-01).
        default_environment: Some(Some("Work".into())),
        ..SettingsPatch::default()
    })?;
    let pb = Scripted::default();
    core.poll_clipboard(&pb, Some(SOURCE))?;
    for c in clips() {
        pb.copy(c);
        core.poll_clipboard(&pb, Some(SOURCE))?;
    }
    // History stays on, as in the captures ("Pause History").
    // The image, then the note, moved to the Shelf (Stage).
    let listed = core.list_clips()?;
    let image = listed
        .iter()
        .find(|c| c.kind == ClipKind::Image)
        .ok_or("reference image clip missing")?;
    core.tray_add_clip(&image.id, None, false)?;
    let note = listed
        .iter()
        .find(|c| c.label.starts_with("Remember"))
        .ok_or("reference note clip missing")?;
    core.tray_add_clip(&note.id, None, false)?;
    Ok(())
}

#[derive(Default)]
struct Scripted {
    state: Mutex<(ChangeCount, Option<Capture>)>,
}

impl Scripted {
    fn copy(&self, c: Capture) {
        let mut s = self.state.lock().unwrap_or_else(|e| e.into_inner());
        s.0 += 1;
        s.1 = Some(c);
    }
}

impl Pasteboard for Scripted {
    fn write_text(&self, _text: &str) -> Result<ChangeCount, PasteboardError> {
        Err(PasteboardError("read-only".into()))
    }
    fn write_image(&self, _bytes: &[u8]) -> Result<ChangeCount, PasteboardError> {
        Err(PasteboardError("read-only".into()))
    }
    fn change_count(&self) -> ChangeCount {
        self.state.lock().unwrap_or_else(|e| e.into_inner()).0
    }
    fn offered_types(&self) -> Vec<String> {
        Vec::new()
    }
    fn read(&self) -> Option<Capture> {
        self.state
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .1
            .clone()
    }
}

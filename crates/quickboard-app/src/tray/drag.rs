//! Dragging rows out of the Tray into other apps (TRY-63 to TRY-66): files go as promised
//! files written off the UI thread once the drop lands, text as plain text. A row that's part
//! of the selection drags the whole visible selection. Confidential Items never leave: a lone
//! one isn't draggable, and in a selection they're skipped with a notice.
//!
//! Text values of Items are read when the press starts ([`AppState::tray_prefetch_drag`]), so
//! building the drag never reads core on the UI thread. Staged text carries its value already.

use std::io::Write;
use std::sync::Arc;

use quickboard_core::platform::{AuthError, Authorizer};
use quickboard_core::{ClipKind, Core, EntryKind, Kind};
use rune::{DragItem, Tx};

use super::Row;
use crate::state::AppState;

/// Refuses every prompt: drags only read non-Confidential Items, which never ask.
struct NoPrompt;

impl Authorizer for NoPrompt {
    fn authorize(&self, _reason: &str) -> Result<(), AuthError> {
        Err(AuthError("drag-out never prompts".into()))
    }
}

fn io_err(e: String) -> std::io::Error {
    std::io::Error::other(e)
}

/// A file Item streamed to the drop's destination.
fn promise_item(item: DragItem, core: &Arc<Core>, id: String, name: String) -> DragItem {
    let core = Arc::clone(core);
    item.promise(name, move |dest| {
        let (_, mut reader) = core.open_file(&id, &NoPrompt).map_err(io_err)?;
        let mut out = std::fs::File::create(dest)?;
        std::io::copy(&mut reader, &mut out)?;
        out.flush()
    })
}

/// A staged file written to the drop's destination.
fn promise_entry(item: DragItem, core: &Arc<Core>, id: String, name: String) -> DragItem {
    let core = Arc::clone(core);
    item.promise_bytes(name, move || {
        core.tray_image(&id).map(|(_, b)| b).map_err(io_err)
    })
}

/// An image clip written to the drop's destination.
fn promise_clip(item: DragItem, core: &Arc<Core>, id: String, name: String) -> DragItem {
    let core = Arc::clone(core);
    item.promise_bytes(name, move || {
        core.clip_image(&id).map(|(_, b)| b).map_err(io_err)
    })
}

fn file_name(label: &str, ext: &str) -> String {
    let base = if label.trim().is_empty() {
        "file"
    } else {
        label.trim()
    };
    if ext.is_empty() || base.to_ascii_lowercase().ends_with(&format!(".{ext}")) {
        base.to_owned()
    } else {
        format!("{base}.{ext}")
    }
}

impl AppState {
    /// The rows a drag from `id` carries: the visible selection when `id` is in it.
    fn tray_drag_rows(&self, id: &str) -> Vec<Row<'_>> {
        let rows = self.tray_rows();
        if self.tray_ui.selected.contains(id) {
            rows.into_iter()
                .filter(|r| self.tray_ui.selected.contains(r.id()))
                .collect()
        } else {
            rows.into_iter().filter(|r| r.id() == id).collect()
        }
    }

    /// A press began on row `id`: read the text values its drag would carry, off the UI thread.
    pub fn tray_prefetch_drag(&mut self, id: &str) {
        let Some(core) = self.core.clone() else {
            return;
        };
        let wanted: Vec<String> = self
            .tray_drag_rows(id)
            .into_iter()
            .filter(|r| !self.tray_confidential(*r) && !self.tray_file_like(*r))
            .filter_map(|r| match r {
                Row::Board(i) if i.kind == Kind::Text => Some(i.id.clone()),
                Row::Shelf(e) if e.kind == EntryKind::Item => e.item_id.clone(),
                _ => None,
            })
            .filter(|id| !self.tray_ui.drag_text.contains_key(id))
            .collect();
        if wanted.is_empty() {
            return;
        }
        let handle = self.handle.clone();
        let _ = rune::task::spawn("quickboard-tray-drag-text", move || {
            let values: Vec<(String, String)> = wanted
                .into_iter()
                .filter_map(|id| core.get_text_value(&id, &NoPrompt).ok().map(|v| (id, v)))
                .collect();
            handle.update(move |s, _| {
                for (id, v) in values {
                    s.tray_ui.drag_text.insert(id, zeroize::Zeroizing::new(v));
                }
            });
        });
    }

    /// What dragging row `id` out carries, or `None` (nothing draggable). Confidential rows in
    /// a selection are left out; [`AppState::tray_drag_started`] says so.
    pub fn tray_drag_item(&self, id: &str) -> Option<DragItem> {
        let core = self.core.as_ref()?;
        let rows: Vec<Row> = self
            .tray_drag_rows(id)
            .into_iter()
            .filter(|r| !self.tray_confidential(*r))
            .collect();
        let mut item = DragItem::new();
        let mut texts: Vec<String> = Vec::new();
        let mut files = 0;
        for r in &rows {
            match *r {
                Row::Shelf(e) => match e.kind {
                    EntryKind::File => {
                        let name = e.filename.clone().unwrap_or_else(|| e.label.clone());
                        item = promise_entry(item, core, e.id.clone(), name);
                        files += 1;
                    }
                    EntryKind::Text => texts.push(e.value.clone().unwrap_or_default()),
                    EntryKind::Item => {
                        let Some(it) = e.item_id.as_deref().and_then(|i| self.tray_item(i)) else {
                            continue;
                        };
                        if self.tray_file_like(*r) {
                            item = promise_item(item, core, it.id.clone(), self.item_file_name(it));
                            files += 1;
                        } else if let Some(v) = self.tray_ui.drag_text.get(&it.id) {
                            texts.push(v.to_string());
                        }
                    }
                },
                Row::Board(it) => {
                    if self.tray_file_like(*r) {
                        item = promise_item(item, core, it.id.clone(), self.item_file_name(it));
                        files += 1;
                    } else if let Some(v) = self.tray_ui.drag_text.get(&it.id) {
                        texts.push(v.to_string());
                    }
                }
            }
        }
        if !texts.is_empty() {
            item = item.text(texts.join("\n"));
        }
        (files > 0 || !texts.is_empty()).then_some(item)
    }

    fn item_file_name(&self, item: &quickboard_core::Item) -> String {
        let ext = item
            .mime
            .as_deref()
            .map(quickboard_core::mime::ext_for_mime)
            .unwrap_or("");
        file_name(&item.label, ext)
    }

    /// A drag left the panel: say how many Confidential Items it skipped (TRY-66).
    pub fn tray_drag_started(&mut self, id: &str, tx: &mut Tx) {
        let secrets = self
            .tray_drag_rows(id)
            .into_iter()
            .filter(|r| self.tray_confidential(*r))
            .count();
        if secrets > 0 {
            let text = format!(
                "{secrets} confidential item{} skipped \u{2014} paste it instead",
                if secrets > 1 { "s" } else { "" }
            );
            self.tray_notice(&text, None, tx);
        }
    }

    /// What dragging clip `id` out carries: an image as a promised file, text as text.
    pub fn tray_clip_drag_item(&self, id: &str) -> Option<DragItem> {
        let core = self.core.as_ref()?;
        let clip = self.board.clips.iter().find(|c| c.id == id)?;
        match clip.kind {
            ClipKind::Image if clip.has_image => {
                let ext = clip
                    .mime
                    .as_deref()
                    .map(quickboard_core::mime::ext_for_mime)
                    .unwrap_or("png");
                Some(promise_clip(
                    DragItem::new(),
                    core,
                    clip.id.clone(),
                    file_name(&clip.label, ext),
                ))
            }
            ClipKind::Image => None,
            ClipKind::Text => Some(DragItem::new().text(clip.value.clone().unwrap_or_default())),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::file_name;

    #[test]
    fn promised_files_keep_or_gain_their_extension() {
        assert_eq!(file_name("Forest trail", "png"), "Forest trail.png");
        assert_eq!(file_name("shot.PNG", "png"), "shot.PNG");
        assert_eq!(file_name("", ""), "file");
    }
}

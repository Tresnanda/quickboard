//! Thumbnails of staged image files and image clips (TRY-35, TRY-59): read through core and
//! decoded straight to the tile's size by Rune's `ImageCache`, one at a time on the app's
//! [`ImageQueue`]. Board Items use the app's [`crate::thumbs::Thumbs`].

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use quickboard_core::{Clip, ClipKind, Core, TrayEntry};
use rune::{AppHandle, Image, ImageCache, Waker};

use crate::images::ImageQueue;
use crate::state::AppState;

const TILE_PT: f32 = quickboard_theme::space::TRAY_TILE;
const DECODE_SCALE: f32 = 2.0;

#[derive(Default)]
pub struct TrayThumbs {
    cache: Option<Arc<ImageCache>>,
    queue: ImageQueue,
    images: HashMap<String, Image>,
    pending: HashSet<String>,
}

fn entry_key(id: &str) -> String {
    format!("entry:{id}")
}

fn clip_key(id: &str) -> String {
    format!("clip:{id}")
}

impl TrayThumbs {
    pub fn start(&mut self, waker: Waker, queue: ImageQueue) {
        if self.cache.is_none() {
            self.cache = Some(Arc::new(ImageCache::new(waker)));
            self.queue = queue;
        }
    }

    fn get(&self, key: &str) -> Option<&Image> {
        self.images.get(key).filter(|i| i.size().is_some())
    }

    pub fn entry(&self, id: &str) -> Option<&Image> {
        self.get(&entry_key(id))
    }

    pub fn clip(&self, id: &str) -> Option<&Image> {
        self.get(&clip_key(id))
    }

    /// Whether every thumbnail asked for is decoded (snapshots wait for this).
    pub fn settled(&self) -> bool {
        self.pending.is_empty()
            && self
                .images
                .values()
                .all(|i| i.size().is_some() || i.is_not_found())
    }

    /// Load thumbnails that are missing; forget ones whose entry or clip is gone.
    pub fn refresh(
        &mut self,
        entries: &[TrayEntry],
        clips: &[Clip],
        core: &Arc<Core>,
        handle: &AppHandle<AppState>,
    ) {
        let mut wanted: Vec<(String, Load)> = entries
            .iter()
            .filter(|e| super::is_image_entry(e))
            .map(|e| (entry_key(&e.id), Load::Entry(e.id.clone())))
            .collect();
        wanted.extend(
            clips
                .iter()
                .filter(|c| c.kind == ClipKind::Image && (c.has_thumb || c.has_image))
                .map(|c| (clip_key(&c.id), Load::Clip(c.id.clone(), c.has_thumb))),
        );
        let keys: HashSet<&str> = wanted.iter().map(|(k, _)| k.as_str()).collect();
        self.images.retain(|k, _| keys.contains(k.as_str()));
        let Some(cache) = &self.cache else {
            return;
        };
        for (key, load) in wanted {
            if self.images.contains_key(&key) || !self.pending.insert(key.clone()) {
                continue;
            }
            let (core, handle, cache) = (Arc::clone(core), handle.clone(), Arc::clone(cache));
            self.queue.push(move || {
                let image = match load {
                    Load::Entry(id) => core.tray_image(&id),
                    Load::Clip(id, true) => core.clip_thumbnail(&id),
                    Load::Clip(id, false) => core.clip_image(&id),
                }
                .ok()
                .map(|(_, bytes)| cache.load_scaled(bytes, TILE_PT, DECODE_SCALE));
                if let Some(image) = &image {
                    let _ = image.wait();
                }
                handle.update(move |s, _| s.tray_ui.thumbs.loaded(key, image));
            });
        }
    }

    fn loaded(&mut self, key: String, image: Option<Image>) {
        self.pending.remove(&key);
        if let Some(image) = image {
            self.images.insert(key, image);
        }
    }
}

enum Load {
    Entry(String),
    /// A clip, and whether it has a stored thumbnail (else its full image).
    Clip(String, bool),
}

//! Thumbnails of image Items for list rows (SUM-16, SUM-20): read through core and decoded
//! straight to the tile's size by Rune's `ImageCache`, one at a time on the app's
//! [`ImageQueue`], shown once ready.
//!
//! Confidential images never get one: reading them would raise Touch ID.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use quickboard_core::platform::{AuthError, Authorizer};
use quickboard_core::{Core, Item};
use rune::{AppHandle, Image, ImageCache, Waker};

use crate::images::ImageQueue;
use crate::state::AppState;
use crate::summon::is_image_file;

/// The row tile the thumbnail fills, in points, and the pixel density it's decoded for.
const TILE_PT: f32 = quickboard_theme::space::SUMMON_TILE;
const DECODE_SCALE: f32 = 2.0;

#[derive(Default)]
pub struct Thumbs {
    cache: Option<Arc<ImageCache>>,
    queue: ImageQueue,
    images: HashMap<String, Image>,
    pending: HashSet<String>,
}

/// Refuses every prompt: thumbnails are only read for non-Confidential Items, which never ask.
struct NoPrompt;

impl Authorizer for NoPrompt {
    fn authorize(&self, _reason: &str) -> Result<(), AuthError> {
        Err(AuthError("thumbnails never prompt".into()))
    }
}

impl Thumbs {
    /// Start decoding on `queue`; `waker` redraws when an image lands.
    pub fn start(&mut self, waker: Waker, queue: ImageQueue) {
        if self.cache.is_none() {
            self.cache = Some(Arc::new(ImageCache::new(waker)));
            self.queue = queue;
        }
    }

    /// A decoded thumbnail for Item `id`, once ready.
    pub fn get(&self, id: &str) -> Option<&Image> {
        self.images.get(id).filter(|i| i.size().is_some())
    }

    /// Whether every thumbnail asked for is decoded (snapshots wait for this).
    pub fn settled(&self) -> bool {
        self.pending.is_empty()
            && self
                .images
                .values()
                .all(|i| i.size().is_some() || i.is_not_found())
    }

    /// Load thumbnails for image Items that lack one; forget Items that are gone.
    pub fn refresh(&mut self, items: &[Item], core: &Arc<Core>, handle: &AppHandle<AppState>) {
        let wanted: HashSet<&str> = items
            .iter()
            .filter(|i| is_image_file(i) && !i.confidential)
            .map(|i| i.id.as_str())
            .collect();
        self.images.retain(|id, _| wanted.contains(id.as_str()));
        let Some(cache) = &self.cache else {
            return;
        };
        for id in wanted {
            if self.images.contains_key(id) || !self.pending.insert(id.to_owned()) {
                continue;
            }
            let (core, handle, id) = (Arc::clone(core), handle.clone(), id.to_owned());
            let cache = Arc::clone(cache);
            self.queue.push(move || {
                let image = core
                    .read_image(&id, &NoPrompt)
                    .ok()
                    .map(|bytes| cache.load_scaled(bytes, TILE_PT, DECODE_SCALE));
                if let Some(image) = &image {
                    let _ = image.wait();
                }
                handle.update(move |s, _| s.thumbs.loaded(id, image));
            });
        }
    }

    fn loaded(&mut self, id: String, image: Option<Image>) {
        self.pending.remove(&id);
        if let Some(image) = image {
            self.images.insert(id, image);
        }
    }
}

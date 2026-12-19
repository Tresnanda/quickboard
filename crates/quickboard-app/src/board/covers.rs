//! Covers and photos for the board, decoded off the UI thread.
//!
//! Every picture comes from core: a Category's or Environment's cover (`Core::cover_image`: its
//! cover image, or the generated Silk/Dither cover, cached encrypted by core so it is drawn once),
//! the avatar (`Core::avatar_cover`), a header preview that has no owner yet (the New item sheet,
//! the environment modal, the detail card) drawn by core's renderer (`covers::render`), a
//! non-Confidential image Item's photo, or an image the person just picked.
//!
//! A cover is asked for by a key that names every input it depends on (owner, size, tint, style,
//! cover version, name), so a change asks for a new picture and the old one is dropped. The board
//! asks on every poll ([`crate::board::BoardUi`]), and a picture shows once it has decoded.
//!
//! A photo (an owner's cover image, the profile photo, an Item's photo) decodes straight to the
//! size it's drawn at, never whole: a 1600 × 1000 cover on a 178 × 132 pt folder card is 356 × 264
//! pixels. Pictures read and decode one at a time on the app's [`ImageQueue`].

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use quickboard_core::appearance::OwnerKind;
use quickboard_core::covers::{self, CoverSource, CoverSpec};
use quickboard_core::platform::{AuthError, Authorizer};
use quickboard_core::{Core, CoverStyle, Tint};
use rune::{AppHandle, Image, ImageCache, SurfaceFit, Waker};

use crate::images::ImageQueue;
use crate::state::AppState;

/// What to load.
#[derive(Clone, Debug, PartialEq)]
pub enum CoverReq {
    /// A Category's or Environment's cover, `w`×`h` pixels.
    Owner {
        kind: OwnerKind,
        id: String,
        w: u32,
        h: u32,
    },
    /// The avatar (the profile photo, else its generated cover).
    Avatar { w: u32, h: u32 },
    /// A generated cover with no owner: a header preview.
    Render {
        style: CoverStyle,
        tint: Tint,
        seed: String,
        w: u32,
        h: u32,
    },
    /// A non-Confidential image Item's photo.
    ItemPhoto { id: String },
    /// Image bytes already in hand (a picked photo, a crop).
    Bytes(Arc<[u8]>),
}

/// Refuses every prompt: photos are only read for non-Confidential Items, which never ask.
struct NoPrompt;

impl Authorizer for NoPrompt {
    fn authorize(&self, _reason: &str) -> Result<(), AuthError> {
        Err(AuthError("covers never prompt".into()))
    }
}

/// The largest an Item's photo is drawn, in points: the detail card's full-photo preview is at
/// most 720 pt wide (`board::detail`), and tall photos are as tall as the window allows.
pub const PHOTO_MAX_PT: [f32; 2] = [720.0, 1440.0];
/// The pixels per point covers and photos decode for (Retina).
const SCALE: f32 = 2.0;

enum Loaded {
    /// Encoded image bytes, decoded to fit in (`SurfaceFit::Fit`) or cover
    /// (`SurfaceFit::Fill`) a box of this many points.
    Encoded(Vec<u8>, [f32; 2], SurfaceFit),
    Rgba(u32, u32, Vec<u8>),
}

impl CoverReq {
    /// The box a photo for this request decodes to, in points, and how it fills it.
    fn decode_box(&self) -> ([f32; 2], SurfaceFit) {
        let px = |w: &u32, h: &u32| [*w as f32 / SCALE, *h as f32 / SCALE];
        match self {
            CoverReq::Owner { w, h, .. }
            | CoverReq::Avatar { w, h }
            | CoverReq::Render { w, h, .. } => (px(w, h), SurfaceFit::Fill),
            // The profile editor's preview (the large avatar) is the only one.
            CoverReq::Bytes(_) => (
                px(&super::px::AVATAR_LARGE.0, &super::px::AVATAR_LARGE.1),
                SurfaceFit::Fill,
            ),
            CoverReq::ItemPhoto { .. } => (PHOTO_MAX_PT, SurfaceFit::Fit),
        }
    }
}

/// The decoded pictures, by key.
#[derive(Default)]
pub struct Covers {
    cache: Option<Arc<ImageCache>>,
    queue: ImageQueue,
    images: HashMap<String, Image>,
    pending: HashSet<String>,
    /// Keys asked for since the last [`Covers::retain_asked`].
    asked: HashSet<String>,
}

impl Covers {
    /// Start decoding on `queue`; `waker` redraws when a picture lands.
    pub fn start(&mut self, waker: Waker, queue: ImageQueue) {
        if self.cache.is_none() {
            self.cache = Some(Arc::new(ImageCache::new(waker)));
            self.queue = queue;
        }
    }

    /// The picture for `key`, once decoded.
    pub fn get(&self, key: &str) -> Option<&Image> {
        self.images.get(key).filter(|i| i.size().is_some())
    }

    /// Whether every picture asked for has decoded (or failed).
    pub fn settled(&self) -> bool {
        self.pending.is_empty()
            && self
                .images
                .values()
                .all(|i| i.size().is_some() || i.is_not_found())
    }

    /// The keys still loading or decoding (diagnostics: what `covers-ready` waits on).
    pub fn unsettled(&self) -> Vec<String> {
        let mut v: Vec<String> = self.pending.iter().cloned().collect();
        v.extend(
            self.images
                .iter()
                .filter(|(_, i)| i.size().is_none() && !i.is_not_found())
                .map(|(k, i)| format!("{k} ({:?})", i.error())),
        );
        v
    }

    /// Ask for `key`; starts loading it if it isn't loaded or loading.
    pub fn want(
        &mut self,
        key: &str,
        req: CoverReq,
        core: &Arc<Core>,
        handle: &AppHandle<AppState>,
    ) {
        self.asked.insert(key.to_owned());
        if self.images.contains_key(key) || self.pending.contains(key) {
            return;
        }
        let Some(cache) = &self.cache else {
            return;
        };
        if let CoverReq::Bytes(bytes) = &req {
            let ([w, h], fit) = req.decode_box();
            let image = cache.load_resized(bytes.clone(), [w, h], SCALE, fit);
            self.images.insert(key.to_owned(), image);
            return;
        }
        self.pending.insert(key.to_owned());
        let (core, handle, key) = (Arc::clone(core), handle.clone(), key.to_owned());
        let cache = Arc::clone(cache);
        self.queue.push(move || {
            let image = load(&core, req).map(|loaded| decode(&cache, loaded));
            if let Some(image) = &image {
                let _ = image.wait();
            }
            handle.update(move |s, _| s.ui.covers.loaded(key, image));
        });
    }

    /// Pixels already decoded (the cropper's image), as an image to draw.
    pub fn rgba(&self, w: u32, h: u32, rgba: Arc<[u8]>) -> Option<Image> {
        self.cache.as_ref().map(|c| c.rgba(w, h, rgba))
    }

    /// Forget pictures nobody asked for since the last call (they're stale).
    pub fn retain_asked(&mut self) {
        let asked = std::mem::take(&mut self.asked);
        self.images.retain(|k, _| asked.contains(k));
    }

    fn loaded(&mut self, key: String, image: Option<Image>) {
        self.pending.remove(&key);
        if let Some(image) = image {
            self.images.insert(key, image);
        }
    }
}

/// Start decoding `loaded`: a photo at the size it's drawn, generated pixels as they are.
fn decode(cache: &ImageCache, loaded: Loaded) -> Image {
    match loaded {
        Loaded::Encoded(bytes, size, fit) => cache.load_resized(bytes, size, SCALE, fit),
        Loaded::Rgba(w, h, rgba) => cache.rgba(w, h, rgba),
    }
}

fn load(core: &Core, req: CoverReq) -> Option<Loaded> {
    let (size, fit) = req.decode_box();
    let encoded = |bytes| Loaded::Encoded(bytes, size, fit);
    match req {
        CoverReq::Owner { kind, id, w, h } => core
            .cover_image(kind, &id, w, h)
            .ok()
            .map(|(_, png)| encoded(png)),
        CoverReq::Avatar { w, h } => core.avatar_cover(w, h).ok().map(|(_, b)| encoded(b)),
        CoverReq::Render {
            style,
            tint,
            seed,
            w,
            h,
        } => {
            let spec = CoverSpec {
                style,
                source: CoverSource::Tint(tint),
                width: w,
                height: h,
                seed: covers::seed_for(&seed),
            };
            let (w, h) = spec.size();
            Some(Loaded::Rgba(w, h, covers::render(&spec)))
        }
        CoverReq::ItemPhoto { id } => core.read_image(&id, &NoPrompt).ok().map(encoded),
        CoverReq::Bytes(b) => Some(encoded(b.to_vec())),
    }
}

/// A stable short hash for keys (FNV-1a).
pub fn hash(s: &str) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in s.bytes() {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    h
}

/// Core's tint for a theme tint.
pub fn core_tint(t: quickboard_theme::TintName) -> Tint {
    Tint::parse(t.key()).unwrap_or(Tint::Violet)
}

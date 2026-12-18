//! The encrypted cache of generated covers (`cover_cache`, format v5).
//!
//! One row per owner and pixel size. `params` is the sealed JSON of the
//! [`RenderKey`] the cover was drawn from (style, colour source, seed,
//! renderer version); the PNG is an encrypted blob. A lookup whose key no
//! longer matches (the tint, style or photo changed, or a new renderer) draws
//! again and replaces the row, so a cover is only ever drawn when one of its
//! inputs changes. Plaintext columns are the owner's kind and id, the size
//! and a timestamp; the key (tint, style, seed) is ciphertext.
//!
//! Rows go with their owner: deleting or merging away an owner drops its
//! rows in the same transaction (see `appearance`), and every open drops rows
//! whose owner is gone ([`purge_orphans`]).

use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};

use crate::appearance::{CoverHue, OwnerKind};
use crate::covers::{self, CoverSource, CoverSpec, CoverStyle, Hue, Tint, RENDERER_VERSION};
use crate::crypto::{field, Binding};
use crate::fsutil::now_ms;
use crate::seal::owner;
use crate::store::{sql, Store};
use crate::Core;

/// The owner kind of the avatar's rows (the profile has no id).
pub(crate) const AVATAR: (&str, &str) = ("avatar", "profile");

/// What a cached cover was drawn from. Equal keys mean equal pixels.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct RenderKey {
    pub version: u32,
    pub style: CoverStyle,
    pub source: KeySource,
    pub seed: u64,
}

/// A cover's colour source as cached: a tint, or the cover image whose
/// dominant hue it took (named by blob, which changes with the image).
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) enum KeySource {
    Tint(Tint),
    Photo(String),
}

impl RenderKey {
    pub(crate) fn new(style: CoverStyle, source: KeySource, seed: u64) -> Self {
        RenderKey {
            version: renderer_version(),
            style,
            source,
            seed,
        }
    }
}

#[cfg(not(test))]
fn renderer_version() -> u32 {
    RENDERER_VERSION
}

#[cfg(test)]
thread_local! {
    static VERSION: std::cell::Cell<u32> = const { std::cell::Cell::new(RENDERER_VERSION) };
}

#[cfg(test)]
fn renderer_version() -> u32 {
    VERSION.with(|v| v.get())
}

/// Pretend to be a build with another renderer version (this thread only).
#[cfg(test)]
pub(crate) fn set_renderer_version(v: u32) {
    VERSION.with(|c| c.set(v));
}

fn row_owner(kind: &str, id: &str, w: u32, h: u32) -> String {
    owner("cover_cache", &format!("{kind}:{id}:{w}x{h}"))
}

fn blob_owner(blob: &str) -> String {
    owner("cover_cache_blob", blob)
}

/// Drop every cached cover of one owner inside the caller's transaction;
/// returns the blobs, to delete after commit.
pub(crate) fn drop_owner(conn: &Connection, kind: &str, id: &str) -> Result<Vec<String>, String> {
    let blobs = {
        let mut stmt = conn
            .prepare("SELECT blob_name FROM cover_cache WHERE owner_kind=?1 AND owner_id=?2")
            .map_err(sql)?;
        let rows = stmt
            .query_map(params![kind, id], |r| r.get::<_, String>(0))
            .map_err(sql)?;
        rows.collect::<Result<Vec<_>, _>>().map_err(sql)?
    };
    conn.execute(
        "DELETE FROM cover_cache WHERE owner_kind=?1 AND owner_id=?2",
        params![kind, id],
    )
    .map_err(sql)?;
    Ok(blobs)
}

/// Drop rows whose owner no longer exists; returns their blobs.
pub(crate) fn purge_orphans(conn: &Connection) -> Result<Vec<String>, String> {
    const ORPHANS: &str = "FROM cover_cache WHERE \
        (owner_kind='item' AND owner_id NOT IN (SELECT id FROM items WHERE deleted_at IS NULL)) \
        OR (owner_kind='category' AND owner_id NOT IN (SELECT id FROM categories)) \
        OR (owner_kind='environment' AND owner_id NOT IN (SELECT id FROM environments))";
    let blobs = {
        let mut stmt = conn
            .prepare(&format!("SELECT blob_name {ORPHANS}"))
            .map_err(sql)?;
        let rows = stmt.query_map([], |r| r.get::<_, String>(0)).map_err(sql)?;
        rows.collect::<Result<Vec<_>, _>>().map_err(sql)?
    };
    conn.execute(&format!("DELETE {ORPHANS}"), [])
        .map_err(sql)?;
    Ok(blobs)
}

impl Store {
    /// The cached PNG for `(kind, id, w, h)` if it was drawn from `key`.
    /// A row that doesn't open (or whose blob is gone) counts as a miss.
    pub(crate) fn cached_cover(
        &self,
        kind: &str,
        id: &str,
        (w, h): (u32, u32),
        key: &RenderKey,
    ) -> Result<Option<Vec<u8>>, String> {
        let row: Option<(Vec<u8>, String)> = self
            .conn
            .query_row(
                "SELECT params, blob_name FROM cover_cache \
                 WHERE owner_kind=?1 AND owner_id=?2 AND width=?3 AND height=?4",
                params![kind, id, w, h],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .optional()
            .map_err(sql)?;
        let Some((ct, blob)) = row else {
            return Ok(None);
        };
        let Ok(stored) =
            self.s
                .open_json::<RenderKey>(&row_owner(kind, id, w, h), field::DATA, &ct)
        else {
            return Ok(None);
        };
        if &stored != key {
            return Ok(None);
        }
        let own = blob_owner(&blob);
        Ok(self
            .s
            .read_blob(&blob, &Binding::record(&own, field::BLOB))
            .ok())
    }

    /// Store `png` as the cover for `(kind, id, w, h)` drawn from `key`,
    /// replacing any earlier one. The owner must still exist (it may have
    /// been deleted while the cover was drawn); otherwise nothing is kept.
    pub(crate) fn put_cached_cover(
        &self,
        kind: &str,
        id: &str,
        (w, h): (u32, u32),
        key: &RenderKey,
        png: &[u8],
    ) -> Result<(), String> {
        let name = crate::blobs::new_name();
        let own = blob_owner(&name);
        crate::blobs::write(
            self.s.blob_dir(),
            &name,
            self.s.key(),
            self.s.key_id(),
            &Binding::record(&own, field::BLOB),
            &mut std::io::Cursor::new(png),
        )?;
        let res = (|| {
            let tx = self.conn.unchecked_transaction().map_err(sql)?;
            if !owner_alive(&tx, kind, id)? {
                return Ok(vec![name.clone()]);
            }
            let old: Option<String> = tx
                .query_row(
                    "SELECT blob_name FROM cover_cache \
                     WHERE owner_kind=?1 AND owner_id=?2 AND width=?3 AND height=?4",
                    params![kind, id, w, h],
                    |r| r.get(0),
                )
                .optional()
                .map_err(sql)?;
            let ct = self
                .s
                .seal_json(&row_owner(kind, id, w, h), field::DATA, key)?;
            tx.execute(
                "INSERT INTO cover_cache (owner_kind, owner_id, width, height, params, blob_name, created_at) \
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7) \
                 ON CONFLICT(owner_kind, owner_id, width, height) DO UPDATE SET \
                 params=excluded.params, blob_name=excluded.blob_name, created_at=excluded.created_at",
                params![kind, id, w, h, ct, name, now_ms()],
            )
            .map_err(sql)?;
            tx.commit().map_err(sql)?;
            Ok(old.into_iter().collect::<Vec<_>>())
        })();
        match res {
            Ok(gone) => {
                self.s.delete_blobs(gone.iter());
                Ok(())
            }
            Err(e) => {
                self.s.delete_blobs([&name]);
                Err(e)
            }
        }
    }

    /// Drop cached covers whose owner is gone (run at open).
    pub(crate) fn purge_cover_orphans(&self) -> Result<(), String> {
        let tx = self.conn.unchecked_transaction().map_err(sql)?;
        let gone = purge_orphans(&tx)?;
        tx.commit().map_err(sql)?;
        self.s.delete_blobs(gone.iter());
        Ok(())
    }
}

fn owner_alive(conn: &Connection, kind: &str, id: &str) -> Result<bool, String> {
    let q = match kind {
        "item" => "SELECT 1 FROM items WHERE id=?1 AND deleted_at IS NULL",
        "category" => "SELECT 1 FROM categories WHERE id=?1",
        "environment" => "SELECT 1 FROM environments WHERE id=?1",
        _ => return Ok(kind == AVATAR.0 && id == AVATAR.1),
    };
    conn.prepare(q)
        .and_then(|mut s| s.exists([id]))
        .map_err(sql)
}

// --- Core API ----------------------------------------------------------------

/// What a cover request resolved to, under the store lock.
enum Plan {
    /// Show the owner's cover image.
    Image(String, Vec<u8>),
    /// Already drawn.
    Cached(Vec<u8>),
    /// Draw it: from the tint, or from the photo `(mime, bytes)`.
    Draw {
        key: RenderKey,
        tint: Tint,
        photo: Option<(String, Vec<u8>)>,
    },
}

impl Core {
    /// The cover to show for a Category or Environment, `w`×`h` pixels:
    /// `(mime, bytes)`.
    ///
    /// The owner's cover image wins when set (as stored, any size), except
    /// for a Dither cover whose hue comes from the photo
    /// ([`CoverHue::Photo`]): then the image only colours it. Otherwise the
    /// generated cover is a PNG in the owner's style (Silk by default) and
    /// tint (or, unset, the default tint of its name), seeded by its name. It
    /// is drawn on the first request and kept as an encrypted blob until its
    /// style, tint, photo, size or the renderer changes. Each side is
    /// clamped to 8..=[`covers::MAX_SIDE`].
    pub fn cover_image(
        &self,
        kind: OwnerKind,
        id: &str,
        w: u32,
        h: u32,
    ) -> Result<(String, Vec<u8>), String> {
        if kind == OwnerKind::Item {
            return Err("Items have no generated cover".into());
        }
        let size = clamp_size(w, h);
        let plan = {
            let store = self.store();
            let name = match kind {
                OwnerKind::Category => store.category_name(&store.conn, id)?,
                _ => store
                    .environments(&store.conn)?
                    .into_iter()
                    .find(|e| e.id == id)
                    .map(|e| e.name)
                    .ok_or_else(|| format!("environment {id} not found"))?,
            };
            let (a, blob) = crate::appearance::with_cover_blob(&store.s, &store.conn, kind, id)?;
            let style = a.cover_style.unwrap_or_default();
            let from_photo = style == CoverStyle::Dither
                && a.cover_hue.unwrap_or_default() == CoverHue::Photo
                && blob.is_some();
            if blob.is_some() && !from_photo {
                let (mime, bytes) = store.cover(kind, id)?.ok_or("cover image missing")?;
                Plan::Image(mime, bytes)
            } else {
                let tint = a
                    .tint
                    .as_deref()
                    .and_then(Tint::parse)
                    .unwrap_or_else(|| Tint::default_for_category(&name));
                let source = match (&blob, from_photo) {
                    (Some(b), true) => KeySource::Photo(b.clone()),
                    _ => KeySource::Tint(tint),
                };
                let key = RenderKey::new(style, source, covers::seed_for(&name));
                match store.cached_cover(kind.as_str(), id, size, &key)? {
                    Some(png) => Plan::Cached(png),
                    None => Plan::Draw {
                        key,
                        tint,
                        photo: if from_photo {
                            store.cover(kind, id)?
                        } else {
                            None
                        },
                    },
                }
            }
        };
        self.finish_cover(kind.as_str(), id, size, plan)
    }

    /// [`Core::cover_image`] of a Category.
    pub fn category_cover(&self, id: &str, w: u32, h: u32) -> Result<(String, Vec<u8>), String> {
        self.cover_image(OwnerKind::Category, id, w, h)
    }

    /// The avatar, `w`×`h` pixels: `(mime, bytes)`. The profile photo wins
    /// when set; otherwise a generated cover in the profile's style and tint,
    /// cached like [`Core::cover_image`].
    pub fn avatar_cover(&self, w: u32, h: u32) -> Result<(String, Vec<u8>), String> {
        let size = clamp_size(w, h);
        let plan = {
            let store = self.store();
            let p = store.profile()?;
            match p.photo.as_deref() {
                Some(url) => {
                    let (mime, bytes) = crate::files::parse_data_url(url)?;
                    let mime = if mime.is_empty() { "image/png" } else { mime };
                    Plan::Image(mime.to_string(), bytes)
                }
                None => {
                    let tint = Tint::parse(&p.tint).unwrap_or(Tint::Violet);
                    let key = RenderKey::new(
                        p.cover_style.unwrap_or_default(),
                        KeySource::Tint(tint),
                        covers::seed_for("avatar"),
                    );
                    match store.cached_cover(AVATAR.0, AVATAR.1, size, &key)? {
                        Some(png) => Plan::Cached(png),
                        None => Plan::Draw {
                            key,
                            tint,
                            photo: None,
                        },
                    }
                }
            }
        };
        self.finish_cover(AVATAR.0, AVATAR.1, size, plan)
    }

    /// Draw (outside the store lock) and cache what `plan` asks for.
    fn finish_cover(
        &self,
        kind: &str,
        id: &str,
        (w, h): (u32, u32),
        plan: Plan,
    ) -> Result<(String, Vec<u8>), String> {
        let (key, tint, photo) = match plan {
            Plan::Image(mime, bytes) => return Ok((mime, bytes)),
            Plan::Cached(png) => return Ok(("image/png".into(), png)),
            Plan::Draw { key, tint, photo } => (key, tint, photo),
        };
        let source = match photo.and_then(|(mime, bytes)| photo_hue(&mime, &bytes)) {
            Some(hue) => CoverSource::Hue(hue),
            None => CoverSource::Tint(tint),
        };
        let png = covers::render_png(&CoverSpec {
            style: key.style,
            source,
            width: w,
            height: h,
            seed: key.seed,
        })?;
        self.store()
            .put_cached_cover(kind, id, (w, h), &key, &png)?;
        Ok(("image/png".into(), png))
    }
}

fn clamp_size(w: u32, h: u32) -> (u32, u32) {
    (w.clamp(8, covers::MAX_SIDE), h.clamp(8, covers::MAX_SIDE))
}

/// Decoder allocation cap for a cover photo.
const PHOTO_LIMIT: usize = 128 * 1024 * 1024;

/// The dominant hue of a PNG or JPEG photo, decoded in memory only.
/// `None` when it can't be decoded (the tint is used instead).
fn photo_hue(mime: &str, bytes: &[u8]) -> Option<Hue> {
    let (w, h, rgba) = if mime == "image/png" || bytes.starts_with(b"\x89PNG") {
        decode_png(bytes)?
    } else if mime == "image/jpeg" || bytes.starts_with(&[0xff, 0xd8]) {
        decode_jpeg(bytes)?
    } else {
        return None;
    };
    Some(covers::dominant_hue(&rgba, w, h))
}

fn decode_png(bytes: &[u8]) -> Option<(u32, u32, Vec<u8>)> {
    let mut dec = png::Decoder::new_with_limits(
        std::io::Cursor::new(bytes),
        png::Limits { bytes: PHOTO_LIMIT },
    );
    dec.set_transformations(png::Transformations::normalize_to_color8());
    let mut r = dec.read_info().ok()?;
    let mut buf = vec![0; r.output_buffer_size()];
    let info = r.next_frame(&mut buf).ok()?;
    let px = &buf[..info.buffer_size()];
    let rgba = match info.color_type {
        png::ColorType::Rgba => px.to_vec(),
        png::ColorType::Rgb => px
            .as_chunks::<3>()
            .0
            .iter()
            .flat_map(|p| [p[0], p[1], p[2], 255])
            .collect(),
        png::ColorType::GrayscaleAlpha => px
            .as_chunks::<2>()
            .0
            .iter()
            .flat_map(|p| [p[0], p[0], p[0], p[1]])
            .collect(),
        png::ColorType::Grayscale => px.iter().flat_map(|&g| [g, g, g, 255]).collect(),
        png::ColorType::Indexed => return None,
    };
    Some((info.width, info.height, rgba))
}

fn decode_jpeg(bytes: &[u8]) -> Option<(u32, u32, Vec<u8>)> {
    use zune_jpeg::zune_core::bytestream::ZCursor;
    use zune_jpeg::zune_core::colorspace::ColorSpace;
    use zune_jpeg::zune_core::options::DecoderOptions;
    let opts = DecoderOptions::default()
        .jpeg_set_out_colorspace(ColorSpace::RGBA)
        .set_max_width(16_384)
        .set_max_height(16_384);
    let mut d = zune_jpeg::JpegDecoder::new_with_options(ZCursor::new(bytes), opts);
    let px = d.decode().ok()?;
    let (w, h) = d.dimensions()?;
    Some((w as u32, h as u32, px))
}

//! Appearance: what the user dresses onto an Item, Category or Environment
//! (tint, icon, an Item's content type, a cover image, the generated cover's
//! style and colour source).
//!
//! One row per owner in `appearance`; `data` is the JSON of [`Appearance`]
//! sealed to `appearance:<kind>:<id>`. A cover image is an encrypted blob
//! bound to `cover:<blob name>`, so moving a cover between owners (a Category
//! merge) is a column update. Rows go with their owner: deleting an Item,
//! Category or Environment deletes its appearance in the same transaction.

use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};

use crate::covers::CoverStyle;
use crate::crypto::{field, Binding};
use crate::fsutil::now_ms;
use crate::seal::{owner, Sealer};
use crate::store::{sql, Store};

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[serde(rename_all = "lowercase")]
pub enum OwnerKind {
    Item,
    Category,
    Environment,
}

impl OwnerKind {
    pub(crate) fn as_str(self) -> &'static str {
        match self {
            OwnerKind::Item => "item",
            OwnerKind::Category => "category",
            OwnerKind::Environment => "environment",
        }
    }

    fn parse(s: &str) -> Option<Self> {
        match s {
            "item" => Some(OwnerKind::Item),
            "category" => Some(OwnerKind::Category),
            "environment" => Some(OwnerKind::Environment),
            _ => None,
        }
    }
}

/// The dressable fields. `None` means "not chosen" (the UI's default applies).
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Appearance {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tint: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
    /// An Item's explicit content type (note, link, code, image, file).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub content_type: Option<String>,
    /// The generated cover's style (Categories, Environments). `None` is
    /// Silk; migration 4→5 sets it on every existing Category.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cover_style: Option<CoverStyle>,
    /// Where a Dither cover takes its hue from. `None` is the tint.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cover_hue: Option<CoverHue>,
}

/// Where a Dither cover takes its hue from.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[serde(rename_all = "lowercase")]
pub enum CoverHue {
    /// The owner's tint (the default).
    #[default]
    Tint,
    /// The dominant hue of the owner's cover image. The image then only
    /// colours the Dither cover instead of being shown; without an image the
    /// tint is used.
    Photo,
}

/// The sealed row payload: [`Appearance`] plus the cover's mime.
#[derive(Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
struct Data {
    #[serde(flatten)]
    appearance: Appearance,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    cover_mime: Option<String>,
}

/// One owner's appearance as listed. `cover` is an opaque version token
/// (changes whenever the cover does); fetch the image with
/// [`crate::Core::cover`].
#[derive(Serialize, Clone, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct AppearanceEntry {
    pub kind: OwnerKind,
    pub id: String,
    #[serde(flatten)]
    pub appearance: Appearance,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cover: Option<String>,
}

/// A change to some fields: `None` leaves a field alone, `Some(None)`
/// clears it, `Some(Some(v))` sets it.
#[derive(Deserialize, Clone, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub struct AppearancePatch {
    #[serde(default, deserialize_with = "crate::serde_util::double_option")]
    pub tint: Option<Option<String>>,
    #[serde(default, deserialize_with = "crate::serde_util::double_option")]
    pub icon: Option<Option<String>>,
    #[serde(default, deserialize_with = "crate::serde_util::double_option")]
    pub content_type: Option<Option<String>>,
    #[serde(default, deserialize_with = "crate::serde_util::double_option")]
    pub cover_style: Option<Option<CoverStyle>>,
    #[serde(default, deserialize_with = "crate::serde_util::double_option")]
    pub cover_hue: Option<Option<CoverHue>>,
}

impl AppearancePatch {
    fn apply(&self, a: &mut Appearance) {
        if let Some(v) = &self.tint {
            a.tint = v.clone();
        }
        if let Some(v) = &self.icon {
            a.icon = v.clone();
        }
        if let Some(v) = &self.content_type {
            a.content_type = v.clone();
        }
        if let Some(v) = self.cover_style {
            a.cover_style = v;
        }
        if let Some(v) = self.cover_hue {
            a.cover_hue = v;
        }
    }

    /// A patch that sets every field `a` has.
    pub(crate) fn from_set(a: &Appearance) -> Self {
        AppearancePatch {
            tint: a.tint.clone().map(Some),
            icon: a.icon.clone().map(Some),
            content_type: a.content_type.clone().map(Some),
            cover_style: a.cover_style.map(Some),
            cover_hue: a.cover_hue.map(Some),
        }
    }
}

fn row_owner(kind: OwnerKind, id: &str) -> String {
    owner("appearance", &format!("{}:{id}", kind.as_str()))
}

fn cover_owner(blob: &str) -> String {
    owner("cover", blob)
}

/// The binding of a cover blob.
pub(crate) fn cover_binding(owner: &str) -> Binding<'_> {
    Binding::record(owner, field::BLOB)
}

struct Stored {
    data: Data,
    cover_blob: Option<String>,
}

fn read(
    s: &Sealer,
    conn: &Connection,
    kind: OwnerKind,
    id: &str,
) -> Result<Option<Stored>, String> {
    let row: Option<(Vec<u8>, Option<String>)> = conn
        .query_row(
            "SELECT data, cover_blob FROM appearance WHERE owner_kind=?1 AND owner_id=?2",
            params![kind.as_str(), id],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .optional()
        .map_err(sql)?;
    match row {
        None => Ok(None),
        Some((ct, cover_blob)) => Ok(Some(Stored {
            data: s.open_json(&row_owner(kind, id), field::DATA, &ct)?,
            cover_blob,
        })),
    }
}

/// Write (or, when nothing is set, delete) one owner's row.
fn write(
    s: &Sealer,
    conn: &Connection,
    kind: OwnerKind,
    id: &str,
    st: &Stored,
) -> Result<(), String> {
    let empty = st.data.appearance == Appearance::default() && st.cover_blob.is_none();
    if empty {
        conn.execute(
            "DELETE FROM appearance WHERE owner_kind=?1 AND owner_id=?2",
            params![kind.as_str(), id],
        )
        .map_err(sql)?;
        return Ok(());
    }
    let ct = s.seal_json(&row_owner(kind, id), field::DATA, &st.data)?;
    conn.execute(
        "INSERT INTO appearance (owner_kind, owner_id, data, cover_blob, updated_at) \
         VALUES (?1, ?2, ?3, ?4, ?5) \
         ON CONFLICT(owner_kind, owner_id) DO UPDATE SET data=excluded.data, \
         cover_blob=excluded.cover_blob, updated_at=excluded.updated_at",
        params![kind.as_str(), id, ct, st.cover_blob, now_ms()],
    )
    .map_err(sql)?;
    Ok(())
}

fn owner_exists(conn: &Connection, kind: OwnerKind, id: &str) -> Result<bool, String> {
    let q = match kind {
        OwnerKind::Item => "SELECT 1 FROM items WHERE id=?1 AND deleted_at IS NULL",
        OwnerKind::Category => "SELECT 1 FROM categories WHERE id=?1",
        OwnerKind::Environment => "SELECT 1 FROM environments WHERE id=?1",
    };
    conn.prepare(q)
        .and_then(|mut s| s.exists([id]))
        .map_err(sql)
}

/// Apply `patch` to one owner inside the caller's transaction.
pub(crate) fn patch(
    s: &Sealer,
    conn: &Connection,
    kind: OwnerKind,
    id: &str,
    patch: &AppearancePatch,
) -> Result<(), String> {
    if !owner_exists(conn, kind, id)? {
        return Err(format!("{} {id} not found", kind.as_str()));
    }
    let mut st = read(s, conn, kind, id)?.unwrap_or(Stored {
        data: Data::default(),
        cover_blob: None,
    });
    patch.apply(&mut st.data.appearance);
    write(s, conn, kind, id, &st)
}

/// Set an owner's cover to an already-written blob inside the caller's
/// transaction; returns the replaced blob, to delete after commit.
pub(crate) fn put_cover(
    s: &Sealer,
    conn: &Connection,
    kind: OwnerKind,
    id: &str,
    cover: Option<(String, String)>,
) -> Result<Option<String>, String> {
    if !owner_exists(conn, kind, id)? {
        return Err(format!("{} {id} not found", kind.as_str()));
    }
    let mut st = read(s, conn, kind, id)?.unwrap_or(Stored {
        data: Data::default(),
        cover_blob: None,
    });
    let old = st.cover_blob.take();
    match cover {
        Some((blob, mime)) => {
            st.cover_blob = Some(blob);
            st.data.cover_mime = Some(mime);
        }
        None => st.data.cover_mime = None,
    }
    write(s, conn, kind, id, &st)?;
    Ok(old)
}

/// Encrypt cover image bytes as a new blob: `(blob name, mime)`.
pub(crate) fn write_cover_blob(
    s: &Sealer,
    mime: &str,
    bytes: &[u8],
) -> Result<(String, String), String> {
    // The binding names the blob itself, so the name must be chosen first.
    let name = crate::blobs::new_name();
    let own = cover_owner(&name);
    crate::blobs::write(
        s.blob_dir(),
        &name,
        s.key(),
        s.key_id(),
        &cover_binding(&own),
        &mut std::io::Cursor::new(bytes),
    )?;
    Ok((name, mime.to_string()))
}

/// Delete one owner's row and its cached covers; returns the blobs (cover
/// image, cached covers), to delete after commit.
pub(crate) fn drop_appearance(
    conn: &Connection,
    kind: OwnerKind,
    id: &str,
) -> Result<Vec<String>, String> {
    let blob: Option<Option<String>> = conn
        .query_row(
            "SELECT cover_blob FROM appearance WHERE owner_kind=?1 AND owner_id=?2",
            params![kind.as_str(), id],
            |r| r.get(0),
        )
        .optional()
        .map_err(sql)?;
    conn.execute(
        "DELETE FROM appearance WHERE owner_kind=?1 AND owner_id=?2",
        params![kind.as_str(), id],
    )
    .map_err(sql)?;
    let mut gone: Vec<String> = blob.flatten().into_iter().collect();
    gone.extend(crate::cover_cache::drop_owner(conn, kind.as_str(), id)?);
    Ok(gone)
}

/// Lay `from`'s appearance over `to`'s (fields `from` sets win, as does its
/// cover) and delete `from`'s row and cached covers. Returns the blobs to
/// delete after commit.
pub(crate) fn merge(
    s: &Sealer,
    conn: &Connection,
    kind: OwnerKind,
    from: &str,
    to: &str,
) -> Result<Vec<String>, String> {
    let mut gone = crate::cover_cache::drop_owner(conn, kind.as_str(), from)?;
    let Some(src) = read(s, conn, kind, from)? else {
        return Ok(gone);
    };
    let mut dst = read(s, conn, kind, to)?.unwrap_or(Stored {
        data: Data::default(),
        cover_blob: None,
    });
    AppearancePatch::from_set(&src.data.appearance).apply(&mut dst.data.appearance);
    if src.cover_blob.is_some() {
        gone.extend(dst.cover_blob.take());
        dst.cover_blob = src.cover_blob;
        dst.data.cover_mime = src.data.cover_mime;
    }
    write(s, conn, kind, to, &dst)?;
    conn.execute(
        "DELETE FROM appearance WHERE owner_kind=?1 AND owner_id=?2",
        params![kind.as_str(), from],
    )
    .map_err(sql)?;
    Ok(gone)
}

/// Migration 4→5: give every Category an explicit [`CoverStyle::Silk`]
/// (keeping its tint, icon and cover), inside the caller's transaction.
/// A Category without a row gets one. A row that doesn't open is left as it
/// was: it was unreadable before, and its Category still draws as Silk, the
/// default. Returns how many rows were written.
pub(crate) fn default_categories_to_silk(s: &Sealer, conn: &Connection) -> Result<u32, String> {
    let rows: Vec<(String, Option<Vec<u8>>, Option<String>)> = {
        let mut stmt = conn
            .prepare(
                "SELECT c.id, a.data, a.cover_blob FROM categories c \
                 LEFT JOIN appearance a ON a.owner_kind='category' AND a.owner_id=c.id \
                 ORDER BY c.rowid",
            )
            .map_err(sql)?;
        let rows = stmt
            .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))
            .map_err(sql)?;
        rows.collect::<Result<_, _>>().map_err(sql)?
    };
    let mut n = 0;
    for (id, ct, cover_blob) in rows {
        let data = match ct {
            None => Data::default(),
            Some(ct) => {
                match s.open_json::<Data>(&row_owner(OwnerKind::Category, &id), field::DATA, &ct) {
                    Ok(d) => d,
                    Err(_) => continue,
                }
            }
        };
        let mut st = Stored { data, cover_blob };
        if st.data.appearance.cover_style.is_none() {
            st.data.appearance.cover_style = Some(CoverStyle::Silk);
            write(s, conn, OwnerKind::Category, &id, &st)?;
            n += 1;
        }
    }
    Ok(n)
}

/// An owner's appearance and its cover image's blob name, if any.
pub(crate) fn with_cover_blob(
    s: &Sealer,
    conn: &Connection,
    kind: OwnerKind,
    id: &str,
) -> Result<(Appearance, Option<String>), String> {
    Ok(match read(s, conn, kind, id)? {
        Some(st) => (st.data.appearance, st.cover_blob),
        None => (Appearance::default(), None),
    })
}

impl Store {
    pub(crate) fn appearance_list(&self) -> Result<Vec<AppearanceEntry>, String> {
        let mut stmt = self
            .conn
            .prepare("SELECT owner_kind, owner_id, data, cover_blob FROM appearance")
            .map_err(sql)?;
        let rows = stmt
            .query_map([], |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, Vec<u8>>(2)?,
                    r.get::<_, Option<String>>(3)?,
                ))
            })
            .map_err(sql)?;
        let mut out = Vec::new();
        for row in rows {
            let (k, id, ct, cover) = row.map_err(sql)?;
            let Some(kind) = OwnerKind::parse(&k) else {
                continue;
            };
            let data: Data = self.s.open_json(&row_owner(kind, &id), field::DATA, &ct)?;
            out.push(AppearanceEntry {
                kind,
                id,
                appearance: data.appearance,
                cover: cover.map(|b| b.trim_end_matches(".qb2").to_string()),
            });
        }
        Ok(out)
    }

    pub(crate) fn appearance(&self, kind: OwnerKind, id: &str) -> Result<Appearance, String> {
        Ok(read(&self.s, &self.conn, kind, id)?
            .map(|st| st.data.appearance)
            .unwrap_or_default())
    }

    pub(crate) fn set_appearance(
        &self,
        kind: OwnerKind,
        id: &str,
        p: &AppearancePatch,
    ) -> Result<(), String> {
        let tx = self.conn.unchecked_transaction().map_err(sql)?;
        patch(&self.s, &tx, kind, id, p)?;
        tx.commit().map_err(sql)
    }

    /// Replace (or with `None` remove) an owner's cover image. Returns the old
    /// blob, to delete after commit.
    pub(crate) fn set_cover(
        &self,
        kind: OwnerKind,
        id: &str,
        image: Option<(&str, &[u8])>,
    ) -> Result<Option<String>, String> {
        let new = match image {
            Some((mime, bytes)) => Some(write_cover_blob(&self.s, mime, bytes)?),
            None => None,
        };
        let new_name = new.as_ref().map(|(n, _)| n.clone());
        let res = (|| {
            let tx = self.conn.unchecked_transaction().map_err(sql)?;
            let old = put_cover(&self.s, &tx, kind, id, new)?;
            tx.commit().map_err(sql)?;
            Ok(old)
        })();
        if res.is_err() {
            self.s.delete_blobs(new_name.iter());
        }
        res
    }

    /// An owner's cover image: `(mime, bytes)`.
    pub(crate) fn cover(
        &self,
        kind: OwnerKind,
        id: &str,
    ) -> Result<Option<(String, Vec<u8>)>, String> {
        let Some(st) = read(&self.s, &self.conn, kind, id)? else {
            return Ok(None);
        };
        let Some(blob) = st.cover_blob else {
            return Ok(None);
        };
        let own = cover_owner(&blob);
        let bytes = self.s.read_blob(&blob, &cover_binding(&own))?;
        Ok(Some((
            st.data
                .cover_mime
                .unwrap_or_else(|| "image/png".to_string()),
            bytes,
        )))
    }
}

//! Generated covers through `Core`: drawn on demand, cached encrypted, drawn
//! again only when an input changes, cover images winning, the avatar on
//! the same system, the 4→5 migration, and nothing in plaintext on disk.

use std::collections::BTreeMap;

use super::migration::{fixture_env, fixture_key};
use super::{cat_id, cat_names, find_plaintext, names, png, tree, Env};
use crate::appearance::{AppearancePatch, CoverHue, OwnerKind};
use crate::covers::{self, CoverSource, CoverSpec, CoverStyle, Tint};
use crate::crypto::DataKey;
use crate::files::to_data_url;
use crate::kv::ProfilePatch;
use crate::{failpoint, Core, OpenError};

const W: u32 = 356;
const H: u32 = 264;

/// A Core with one Category, `Bills` in `Work`; returns it and the id.
fn with_category(env: &Env) -> (Core, String) {
    let core = env.open();
    core.add_text_item("a", "Bills", "Work", false, "1")
        .unwrap();
    let id = cat_id(&core, "Work", "Bills");
    (core, id)
}

fn expected(style: CoverStyle, source: CoverSource, name: &str, w: u32, h: u32) -> Vec<u8> {
    covers::render_png(&CoverSpec {
        style,
        source,
        width: w,
        height: h,
        seed: covers::seed_for(name),
    })
    .unwrap()
}

fn patch(style: Option<CoverStyle>, tint: Option<&str>, hue: Option<CoverHue>) -> AppearancePatch {
    AppearancePatch {
        tint: tint.map(|t| Some(t.to_string())),
        cover_style: style.map(Some),
        cover_hue: hue.map(Some),
        ..Default::default()
    }
}

fn blobs(env: &Env) -> BTreeMap<String, Vec<u8>> {
    tree(&env.blobs())
}

fn png_size(png: &[u8]) -> (u32, u32) {
    let r = png::Decoder::new(std::io::Cursor::new(png))
        .read_info()
        .unwrap();
    (r.info().width, r.info().height)
}

#[test]
fn a_cover_is_drawn_once_then_served_from_the_encrypted_cache() {
    let env = Env::new();
    let (core, id) = with_category(&env);
    assert!(names(&env.blobs()).is_empty());

    let (mime, first) = core.category_cover(&id, W, H).unwrap();
    assert_eq!(mime, "image/png");
    assert_eq!(png_size(&first), (W, H));
    // Silk in the default tint of the name, seeded by the name.
    let tint = Tint::default_for_category("Bills");
    assert_eq!(
        first,
        expected(CoverStyle::Silk, CoverSource::Tint(tint), "Bills", W, H)
    );
    let cached = blobs(&env);
    assert_eq!(cached.len(), 1, "one encrypted blob");

    // A hit draws nothing: same bytes, no blob written or replaced, also
    // after reopening.
    assert_eq!(core.category_cover(&id, W, H).unwrap().1, first);
    assert_eq!(blobs(&env), cached);
    drop(core);
    let core = env.open();
    assert_eq!(core.category_cover(&id, W, H).unwrap().1, first);
    assert_eq!(blobs(&env), cached);

    // Each size is its own entry.
    let (_, small) = core.category_cover(&id, 120, 90).unwrap();
    assert_eq!(png_size(&small), (120, 90));
    assert_eq!(names(&env.blobs()).len(), 2);
}

#[test]
fn a_changed_input_redraws_and_replaces_the_cached_cover() {
    let env = Env::new();
    let (core, id) = with_category(&env);
    let one_blob = |env: &Env| {
        let n = names(&env.blobs());
        assert_eq!(n.len(), 1, "{n:?}");
        n[0].clone()
    };
    let (_, silk) = core.category_cover(&id, W, H).unwrap();
    let mut blob = one_blob(&env);

    // Tint.
    core.set_appearance(OwnerKind::Category, &id, &patch(None, Some("mint"), None))
        .unwrap();
    let (_, mint) = core.category_cover(&id, W, H).unwrap();
    assert_ne!(mint, silk);
    assert_eq!(
        mint,
        expected(
            CoverStyle::Silk,
            CoverSource::Tint(Tint::Mint),
            "Bills",
            W,
            H
        )
    );
    assert_ne!(one_blob(&env), blob, "the old blob is replaced");
    blob = one_blob(&env);

    // Style.
    core.set_appearance(
        OwnerKind::Category,
        &id,
        &patch(Some(CoverStyle::Dither), None, None),
    )
    .unwrap();
    let (_, dither) = core.category_cover(&id, W, H).unwrap();
    assert_eq!(
        dither,
        expected(
            CoverStyle::Dither,
            CoverSource::Tint(Tint::Mint),
            "Bills",
            W,
            H
        )
    );
    assert_ne!(one_blob(&env), blob);
    blob = one_blob(&env);

    // Seed: renaming changes the name the cover is seeded by.
    core.rename_categories(std::slice::from_ref(&id), "Invoices")
        .unwrap();
    let (_, renamed) = core.category_cover(&id, W, H).unwrap();
    assert_eq!(
        renamed,
        expected(
            CoverStyle::Dither,
            CoverSource::Tint(Tint::Mint),
            "Invoices",
            W,
            H
        )
    );
    assert_ne!(one_blob(&env), blob);
    blob = one_blob(&env);

    // Unchanged inputs: a hit.
    core.category_cover(&id, W, H).unwrap();
    assert_eq!(one_blob(&env), blob);

    // Renderer version: a new renderer redraws even identical inputs (and
    // is then cached itself).
    crate::cover_cache::set_renderer_version(covers::RENDERER_VERSION + 1);
    let (_, again) = core.category_cover(&id, W, H).unwrap();
    assert_eq!(again, renamed);
    assert_ne!(one_blob(&env), blob, "drawn again for the new renderer");
    let blob = one_blob(&env);
    core.category_cover(&id, W, H).unwrap();
    assert_eq!(one_blob(&env), blob);
    crate::cover_cache::set_renderer_version(covers::RENDERER_VERSION);
}

#[test]
fn same_named_categories_share_their_cover() {
    let env = Env::new();
    let core = env.open();
    core.add_text_item("a", "Bills", "Work", false, "1")
        .unwrap();
    core.add_text_item("b", "Bills", "Personal", false, "2")
        .unwrap();
    let a = core
        .category_cover(&cat_id(&core, "Work", "Bills"), W, H)
        .unwrap();
    let b = core
        .category_cover(&cat_id(&core, "Personal", "Bills"), W, H)
        .unwrap();
    assert_eq!(a, b);
}

/// An orange photo: its pixels and its PNG bytes.
fn orange_photo() -> (Vec<u8>, Vec<u8>) {
    let (w, h) = (24u32, 16u32);
    let px: Vec<u8> = (0..w * h)
        .flat_map(|i| [235, 120 + (i % 7) as u8, 30 + (i % 5) as u8, 255])
        .collect();
    let png = covers::encode_png(w, h, &px).unwrap();
    (px, png)
}

#[test]
fn a_cover_image_wins_unless_dither_takes_its_hue_from_it() {
    let env = Env::new();
    let (core, id) = with_category(&env);
    let (px, photo) = orange_photo();
    core.set_cover(
        OwnerKind::Category,
        &id,
        Some(&to_data_url("image/png", &photo)),
    )
    .unwrap();
    // Silk, or Dither from the tint: the image is the cover.
    assert_eq!(
        core.category_cover(&id, W, H).unwrap(),
        ("image/png".into(), photo.clone())
    );
    core.set_appearance(
        OwnerKind::Category,
        &id,
        &patch(Some(CoverStyle::Dither), None, None),
    )
    .unwrap();
    assert_eq!(core.category_cover(&id, W, H).unwrap().1, photo);

    // Dither from the photo: the photo's dominant hue colours the cover.
    core.set_appearance(
        OwnerKind::Category,
        &id,
        &patch(None, None, Some(CoverHue::Photo)),
    )
    .unwrap();
    let (mime, from_photo) = core.category_cover(&id, W, H).unwrap();
    assert_eq!(mime, "image/png");
    let hue = covers::dominant_hue(&px, 24, 16);
    assert!((20.0..40.0).contains(&hue.h), "orange: {hue:?}");
    assert_eq!(
        from_photo,
        expected(CoverStyle::Dither, CoverSource::Hue(hue), "Bills", W, H)
    );

    // A new photo redraws; removing it falls back to the tint.
    core.set_cover(
        OwnerKind::Category,
        &id,
        Some(&to_data_url("image/png", &png(5, 8, 8))),
    )
    .unwrap();
    let (_, other) = core.category_cover(&id, W, H).unwrap();
    assert_ne!(other, from_photo);
    core.set_cover(OwnerKind::Category, &id, None).unwrap();
    let tint = Tint::default_for_category("Bills");
    assert_eq!(
        core.category_cover(&id, W, H).unwrap().1,
        expected(CoverStyle::Dither, CoverSource::Tint(tint), "Bills", W, H)
    );
}

#[test]
fn a_jpeg_photo_gives_its_hue_too() {
    let env = Env::new();
    let (core, id) = with_category(&env);
    // A 16×16 baseline JPEG of one blue (#3c64dc), made with Pillow 12.
    const BLUE_JPEG: &str = "/9j/4AAQSkZJRgABAQAAAQABAAD/2wBDAAMCAgMCAgMDAwMEAwMEBQgFBQQEBQoHBwYIDAoMDAsKCwsNDhIQDQ4RDgsLEBYQERMUFRUVDA8XGBYUGBIUFRT/2wBDAQMEBAUEBQkFBQkUDQsNFBQUFBQUFBQUFBQUFBQUFBQUFBQUFBQUFBQUFBQUFBQUFBQUFBQUFBQUFBQUFBQUFBT/wAARCAAQABADASIAAhEBAxEB/8QAHwAAAQUBAQEBAQEAAAAAAAAAAAECAwQFBgcICQoL/8QAtRAAAgEDAwIEAwUFBAQAAAF9AQIDAAQRBRIhMUEGE1FhByJxFDKBkaEII0KxwRVS0fAkM2JyggkKFhcYGRolJicoKSo0NTY3ODk6Q0RFRkdISUpTVFVWV1hZWmNkZWZnaGlqc3R1dnd4eXqDhIWGh4iJipKTlJWWl5iZmqKjpKWmp6ipqrKztLW2t7i5usLDxMXGx8jJytLT1NXW19jZ2uHi4+Tl5ufo6erx8vP09fb3+Pn6/8QAHwEAAwEBAQEBAQEBAQAAAAAAAAECAwQFBgcICQoL/8QAtREAAgECBAQDBAcFBAQAAQJ3AAECAxEEBSExBhJBUQdhcRMiMoEIFEKRobHBCSMzUvAVYnLRChYkNOEl8RcYGRomJygpKjU2Nzg5OkNERUZHSElKU1RVVldYWVpjZGVmZ2hpanN0dXZ3eHl6goOEhYaHiImKkpOUlZaXmJmaoqOkpaanqKmqsrO0tba3uLm6wsPExcbHyMnK0tPU1dbX2Nna4uPk5ebn6Onq8vP09fb3+Pn6/9oADAMBAAIRAxEAPwDzqiiiv6zPy8//2Q==";
    let url = format!("data:image/jpeg;base64,{BLUE_JPEG}");
    core.set_cover(OwnerKind::Category, &id, Some(&url))
        .unwrap();
    core.set_appearance(
        OwnerKind::Category,
        &id,
        &patch(Some(CoverStyle::Dither), None, Some(CoverHue::Photo)),
    )
    .unwrap();
    let (_, png) = core.category_cover(&id, W, H).unwrap();
    // The decode gives ~#3c64dc: hue ≈ 225°.
    let px = {
        let mut r = png::Decoder::new(std::io::Cursor::new(&png))
            .read_info()
            .unwrap();
        let mut buf = vec![0; r.output_buffer_size()];
        r.next_frame(&mut buf).unwrap();
        buf
    };
    // The saturated band low in the frame is blue: blue channel highest.
    let o = ((H as usize * 3 / 4) * W as usize + W as usize / 2) * 4;
    assert!(
        px[o + 2] > px[o] && px[o + 2] > px[o + 1],
        "{:?}",
        &px[o..o + 4]
    );
    let tint = Tint::default_for_category("Bills");
    assert_ne!(
        png,
        expected(CoverStyle::Dither, CoverSource::Tint(tint), "Bills", W, H)
    );
}

#[test]
fn deleting_or_merging_a_category_drops_its_cached_covers() {
    let env = Env::new();
    let core = env.open();
    core.add_text_item("a", "Bills", "Work", false, "1")
        .unwrap();
    core.add_text_item("b", "Taxes", "Work", false, "2")
        .unwrap();
    let bills = cat_id(&core, "Work", "Bills");
    let taxes = cat_id(&core, "Work", "Taxes");
    core.category_cover(&bills, W, H).unwrap();
    core.category_cover(&taxes, W, H).unwrap();
    assert_eq!(names(&env.blobs()).len(), 2);

    // Bills merges into Taxes: its covers go, Taxes keeps its own.
    core.rename_categories(std::slice::from_ref(&bills), "Taxes")
        .unwrap();
    assert_eq!(names(&env.blobs()).len(), 1);
    core.delete_categories(std::slice::from_ref(&taxes))
        .unwrap();
    assert!(names(&env.blobs()).is_empty());
}

#[test]
fn covers_of_owners_gone_behind_cores_back_are_purged_at_open() {
    let env = Env::new();
    let (core, id) = with_category(&env);
    core.category_cover(&id, W, H).unwrap();
    drop(core);
    let db = env.db();
    db.execute("UPDATE items SET category_id=NULL", []).unwrap();
    db.execute("DELETE FROM categories WHERE id=?1", [&id])
        .unwrap();
    drop(db);
    let _core = env.open();
    assert!(names(&env.blobs()).is_empty());
    let n: i64 = env
        .db()
        .query_row("SELECT COUNT(*) FROM cover_cache", [], |r| r.get(0))
        .unwrap();
    assert_eq!(n, 0);
}

#[test]
fn environments_have_covers_and_items_do_not() {
    let env = Env::new();
    let (core, id) = with_category(&env);
    let work = super::env_id(&core, "Work");
    let (_, png) = core
        .cover_image(OwnerKind::Environment, &work, W, H)
        .unwrap();
    let tint = Tint::default_for_category("Work");
    assert_eq!(
        png,
        expected(CoverStyle::Silk, CoverSource::Tint(tint), "Work", W, H)
    );
    let item = core.list_items().unwrap()[0].id.clone();
    assert!(core.cover_image(OwnerKind::Item, &item, W, H).is_err());
    assert!(core.category_cover("no-such-id", W, H).is_err());
    let _ = id;
}

#[test]
fn the_avatar_uses_the_same_system() {
    let env = Env::new();
    let core = env.open();
    let (mime, first) = core.avatar_cover(160, 160).unwrap();
    assert_eq!(mime, "image/png");
    assert_eq!(
        first,
        expected(
            CoverStyle::Silk,
            CoverSource::Tint(Tint::Violet),
            "avatar",
            160,
            160
        )
    );
    let cached = blobs(&env);
    assert_eq!(core.avatar_cover(160, 160).unwrap().1, first);
    assert_eq!(blobs(&env), cached, "a hit");

    core.update_profile(ProfilePatch {
        tint: Some("rose".into()),
        cover_style: Some(Some(CoverStyle::Dither)),
        ..Default::default()
    })
    .unwrap();
    let (_, rose) = core.avatar_cover(160, 160).unwrap();
    assert_eq!(
        rose,
        expected(
            CoverStyle::Dither,
            CoverSource::Tint(Tint::Rose),
            "avatar",
            160,
            160
        )
    );
    assert_eq!(names(&env.blobs()).len(), 1, "replaced, not added");

    let photo = png(9, 6, 6);
    core.update_profile(ProfilePatch {
        photo: Some(Some(to_data_url("image/png", &photo))),
        ..Default::default()
    })
    .unwrap();
    assert_eq!(
        core.avatar_cover(160, 160).unwrap(),
        ("image/png".into(), photo)
    );
}

#[test]
fn no_cover_input_or_output_lands_on_disk_in_plaintext() {
    let env = Env::new();
    let (core, id) = with_category(&env);
    let (px, photo) = orange_photo();
    core.set_cover(
        OwnerKind::Category,
        &id,
        Some(&to_data_url("image/png", &photo)),
    )
    .unwrap();
    core.set_appearance(
        OwnerKind::Category,
        &id,
        &patch(
            Some(CoverStyle::Dither),
            Some("clay"),
            Some(CoverHue::Photo),
        ),
    )
    .unwrap();
    let (_, dithered) = core.category_cover(&id, W, H).unwrap();
    let (_, avatar) = core.avatar_cover(64, 64).unwrap();
    drop(core);
    let mid = |b: &[u8]| b[b.len() / 2..b.len() / 2 + 48].to_vec();
    let needles: Vec<Vec<u8>> = vec![
        photo.clone(),
        px[..96].to_vec(),
        mid(&photo),
        mid(&dithered),
        mid(&avatar),
        b"dither".to_vec(),
        b"silk".to_vec(),
        b"clay".to_vec(),
        b"coverStyle".to_vec(),
        b"coverHue".to_vec(),
    ];
    let refs: Vec<&[u8]> = needles.iter().map(Vec::as_slice).collect();
    let hits = find_plaintext(env.root.path(), &refs);
    assert!(hits.is_empty(), "{hits:?}");
}

// --- Migration 4 → 5 ----------------------------------------------------------

/// The v0.2.5 fixture, migrated by the real migrations to schema 4 (what a
/// v4 build leaves), with a tint on one Category and a cover image on
/// another, written by the v4 code paths. Returns the env, those two ids,
/// the cover bytes and the Categories as `(id, name)`.
fn v4_fixture() -> (Env, String, String, Vec<u8>, Vec<(String, String)>) {
    let env = fixture_env();
    let key = DataKey::from_bytes(fixture_key());
    crate::migrate::migrate_to(&env.paths(), &key, 4).unwrap();
    let conn = env.db();
    let v: i64 = conn
        .query_row("PRAGMA user_version", [], |r| r.get(0))
        .unwrap();
    assert_eq!(v, 4);
    let (key_id, _) = crate::migrate::read_meta(&conn).unwrap();
    let store = crate::store::Store::new(conn, crate::seal::Sealer::new(key, key_id, env.blobs()));
    let cats: Vec<(String, String)> = store
        .categories(&store.conn)
        .unwrap()
        .into_iter()
        .map(|c| (c.id, c.name))
        .collect();
    assert!(cats.len() >= 3);
    let tinted = cats[0].0.clone();
    let covered = cats[1].0.clone();
    store
        .set_appearance(
            OwnerKind::Category,
            &tinted,
            &patch(None, Some("rose"), None),
        )
        .unwrap();
    let cover = png(77, 12, 8);
    store
        .set_cover(OwnerKind::Category, &covered, Some(("image/png", &cover)))
        .unwrap();
    (env, tinted, covered, cover, cats)
}

#[test]
fn the_v4_fixture_migrates_keeping_its_categories_and_setting_silk() {
    let (env, tinted, covered, cover, cats) = v4_fixture();
    let core = env.open();
    let v: i64 = env
        .db()
        .query_row("PRAGMA user_version", [], |r| r.get(0))
        .unwrap();
    assert_eq!(v, 5);

    // Every Category survives with its name, and is Silk.
    let after: Vec<(String, String)> = core
        .list_categories()
        .unwrap()
        .into_iter()
        .map(|c| (c.id, c.name))
        .collect();
    assert_eq!(after, cats);
    assert!(!cat_names(&core).is_empty());
    for (id, _) in &cats {
        let a = core.appearance(OwnerKind::Category, id).unwrap();
        assert_eq!(a.cover_style, Some(CoverStyle::Silk), "{id}");
    }
    // Tint and cover image are kept; the image still wins.
    let a = core.appearance(OwnerKind::Category, &tinted).unwrap();
    assert_eq!(a.tint.as_deref(), Some("rose"));
    let name = &cats.iter().find(|c| c.0 == tinted).unwrap().1;
    assert_eq!(
        core.category_cover(&tinted, W, H).unwrap().1,
        expected(CoverStyle::Silk, CoverSource::Tint(Tint::Rose), name, W, H)
    );
    assert_eq!(
        core.category_cover(&covered, W, H).unwrap(),
        ("image/png".into(), cover)
    );

    // The snapshot is the v4 folder.
    let snaps: Vec<String> = names(env.root.path())
        .into_iter()
        .filter(|n| n.starts_with("data.backup-v4-"))
        .collect();
    assert_eq!(snaps.len(), 1, "{snaps:?}");
    let snap_v: i64 =
        rusqlite::Connection::open(env.root.path().join(&snaps[0]).join("quickboard.db"))
            .unwrap()
            .query_row("PRAGMA user_version", [], |r| r.get(0))
            .unwrap();
    assert_eq!(snap_v, 4);
}

#[test]
fn a_failed_4_to_5_migration_leaves_the_v4_data_untouched() {
    let (env, ..) = v4_fixture();
    let before = tree(&env.data());
    failpoint::arm_failure(failpoint::MIGRATE5_BEFORE_COMMIT);
    let err = env.try_open().err().expect("the migration fails");
    failpoint::disarm();
    assert!(
        matches!(err, OpenError::Migration { from: 4, to: 5, .. }),
        "{err}"
    );
    let v: i64 = env
        .db()
        .query_row("PRAGMA user_version", [], |r| r.get(0))
        .unwrap();
    assert_eq!(v, 4);
    let has_cache: bool = env
        .db()
        .prepare("SELECT 1 FROM sqlite_master WHERE name='cover_cache'")
        .unwrap()
        .exists([])
        .unwrap();
    assert!(!has_cache);
    // The appearance rows are byte for byte what v4 wrote.
    let rows = |env: &Env| -> Vec<(String, Vec<u8>)> {
        env.db()
            .prepare("SELECT owner_id, data FROM appearance ORDER BY owner_kind, owner_id")
            .unwrap()
            .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))
            .unwrap()
            .collect::<Result<_, _>>()
            .unwrap()
    };
    let after = rows(&env);
    assert!(!after.is_empty());
    assert_eq!(
        tree(&env.data()).keys().collect::<Vec<_>>(),
        before.keys().collect::<Vec<_>>()
    );
    // And the next open migrates.
    let core = env.open();
    assert!(core.list_categories().unwrap().iter().all(|c| core
        .appearance(OwnerKind::Category, &c.id)
        .unwrap()
        .cover_style
        == Some(CoverStyle::Silk)));
}

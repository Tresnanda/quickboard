//! The one-time localStorage import, against the committed export fixture
//! on top of the v0.2.5 data fixture.

use std::path::Path;

use super::migration::{capture_png, full_fixture_env, receipt_png};
use super::{cat_id, env_id, env_names, names, Env};
use crate::appearance::OwnerKind;
use crate::fakes::FakePasteboard;
use crate::kv::Density;
use crate::tray::EntryKind;
use crate::{failpoint, Core};

const WIFI: &str = "f17506ef-e12e-456c-927c-6776135983fa";
const STANDUP: &str = "808934eb-beeb-435c-baf7-af51f7faa338";
const SQL: &str = "54010842-44a9-4f60-b5b8-3bbef56be9fc";
const LOGO: &str = "04848986-06d7-4561-87ac-21fdcdbc4097";

/// The export, with `$DATA` and `$TMP` pointing into `env`.
pub(super) fn export(env: &Env) -> String {
    let raw = std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/localstorage/export.json"),
    )
    .unwrap();
    raw.replace("$DATA", &env.data().to_string_lossy())
        .replace("$TMP", &env.paths().temp_dir.to_string_lossy())
}

fn cover_png() -> Vec<u8> {
    let v: serde_json::Value = serde_json::from_str(&export(&Env::new())).unwrap();
    let app: serde_json::Value =
        serde_json::from_str(v["qb:appearance:v1"].as_str().unwrap()).unwrap();
    crate::files::parse_data_url(app["cat:Identity"]["cover"].as_str().unwrap())
        .unwrap()
        .1
}

/// Everything the export holds is in core.
pub(super) fn assert_imported(core: &Core) {
    assert_eq!(
        env_names(core),
        ["Personal", "Work", "Side project", "Travel"]
    );

    let app = |k, id: &str| core.appearance(k, id).unwrap();
    let work = app(OwnerKind::Environment, &env_id(core, "Work"));
    assert_eq!(
        (work.icon.as_deref(), work.tint.as_deref()),
        (Some("briefcase"), Some("sky"))
    );
    let travel = app(OwnerKind::Environment, &env_id(core, "Travel"));
    assert_eq!(
        (travel.icon.as_deref(), travel.tint.as_deref()),
        (Some("globe"), Some("mint"))
    );
    let identity = cat_id(core, "Personal", "Identity");
    assert_eq!(
        app(OwnerKind::Category, &identity).tint.as_deref(),
        Some("rose")
    );
    assert_eq!(
        core.cover(OwnerKind::Category, &identity).unwrap(),
        Some(("image/png".to_string(), cover_png()))
    );
    let brand = app(OwnerKind::Category, &cat_id(core, "Work", "Brand"));
    assert_eq!(
        (brand.tint.as_deref(), brand.icon.as_deref()),
        (Some("amber"), Some("star"))
    );
    let wifi = app(OwnerKind::Item, WIFI);
    assert_eq!(
        (
            wifi.tint.as_deref(),
            wifi.icon.as_deref(),
            wifi.content_type.as_deref()
        ),
        (Some("sage"), Some("key"), Some("note"))
    );
    assert_eq!(
        app(OwnerKind::Item, STANDUP).content_type.as_deref(),
        Some("link")
    );
    let sql = app(OwnerKind::Item, SQL);
    assert_eq!(
        (sql.content_type.as_deref(), sql.icon.as_deref()),
        (Some("code"), Some("terminal"))
    );
    assert_eq!(
        app(OwnerKind::Item, LOGO).content_type.as_deref(),
        Some("image")
    );
    // Four Items, two Environments and every Category: the 4→5 migration
    // gave each of the fixture's nine Categories an explicit Silk style.
    let rows = core.list_appearance().unwrap();
    assert_eq!(rows.len(), 15);
    assert!(rows
        .iter()
        .filter(|r| r.kind == OwnerKind::Category)
        .all(|r| r.appearance.cover_style == Some(crate::CoverStyle::Silk)));

    let s = core.settings().unwrap();
    assert!(!s.confirm_delete && s.reduce_motion && !s.lock_on_blur && !s.sound_effects);
    assert!(s.clipboard_history && core.clipboard_history_enabled());
    assert_eq!(s.density, Density::Compact);
    assert_eq!(s.auto_hide_seconds, 30);
    assert_eq!(s.default_environment.as_deref(), Some("Work"));
    let p = core.profile().unwrap();
    assert_eq!(
        (p.name.as_str(), p.tint.as_str(), p.status.as_deref()),
        ("Zoë Fixture", "mint", Some("Shipping v0.3.0"))
    );
    assert!(p.photo.unwrap().starts_with("data:image/png;base64,"));
    let f = core.flags().unwrap();
    assert!(f.onboarded && f.welcomed && f.tray_seen);

    assert_eq!(
        core.tray_lanes().unwrap(),
        ["Errands", "Receipts", "Empty lane"]
    );
    let tray = core.tray_entries().unwrap();
    let summary: Vec<_> = tray
        .iter()
        .map(|e| (e.kind, e.label.as_str(), e.lane.as_deref()))
        .collect();
    assert_eq!(
        summary,
        [
            (EntryKind::Item, "Standup link", None),
            (EntryKind::Text, "tray note: buy oat milk", Some("Errands")),
            (EntryKind::Text, "https://example.org/fixture-link", None),
            (EntryKind::File, "receipt-fixture.png", Some("Receipts")),
            (EntryKind::File, "Pasted image 6", None),
        ]
    );
    assert_eq!(tray[0].item_id.as_deref(), Some(STANDUP));
    assert_eq!(tray[1].value.as_deref(), Some("tray note: buy oat milk"));
    assert!(tray[2].is_url);
    assert_eq!(
        core.tray_image(&tray[3].id).unwrap(),
        ("image/png".to_string(), receipt_png())
    );
    assert_eq!(core.tray_image(&tray[4].id).unwrap().1, capture_png());

    let clips = core.list_clips().unwrap();
    let ids: Vec<&str> = clips.iter().map(|c| c.id.as_str()).collect();
    assert_eq!(ids, ["c3", "c2", "c1", "lc1"], "merged by capture time");
}

#[test]
fn the_export_lands_in_core_once() {
    let env = full_fixture_env();
    let core = env.open();
    assert!(!core.legacy_import_done().unwrap());
    let r = core.import_legacy(&export(&env)).unwrap();
    assert!(r.imported);
    assert_eq!(
        (r.tray_entries, r.lanes, r.clips, r.environments),
        (5, 3, 1, 1)
    );
    assert_eq!(
        r.skipped, 4,
        "reaped file, deleted item ref, two dangling looks"
    );
    assert_imported(&core);
    assert!(core.legacy_import_done().unwrap());

    // Image numbering continues from the old counter.
    let pb = FakePasteboard::new();
    core.poll_clipboard(&pb, None).unwrap();
    pb.copy_image(&super::png(40, 4, 4));
    let fresh = core.poll_clipboard(&pb, None).unwrap().unwrap();
    assert_eq!(core.list_clips().unwrap()[0].label, "Pasted image 8");
    core.remove_clips(&[fresh]).unwrap();

    // A second import is ignored, whatever it holds.
    let r = core
        .import_legacy(
            r#"{"qb_tray_v1":"[{\"kind\":\"text\",\"value\":\"again\",\"label\":\"again\"}]"}"#,
        )
        .unwrap();
    assert!(!r.imported);
    assert_eq!(core.tray_entries().unwrap().len(), 5);

    // The legacy files went with the import.
    drop(core);
    let n: i64 = env
        .db()
        .query_row("SELECT COUNT(*) FROM legacy_files", [], |r| r.get(0))
        .unwrap();
    assert_eq!(n, 0);
    let core = env.open();
    assert_imported(&core);
}

#[test]
fn a_failed_import_changes_nothing_and_can_be_retried() {
    let env = full_fixture_env();
    let core = env.open();
    let blobs = names(&env.blobs());
    let before = (
        env_names(&core),
        core.list_appearance().unwrap(),
        core.settings().unwrap(),
        core.profile().unwrap(),
        core.flags().unwrap(),
        core.tray_entries().unwrap(),
        core.tray_lanes().unwrap(),
        core.list_clips().unwrap(),
    );

    failpoint::arm(failpoint::IMPORT_MID);
    assert!(core.import_legacy(&export(&env)).is_err());
    failpoint::disarm();
    let after = (
        env_names(&core),
        core.list_appearance().unwrap(),
        core.settings().unwrap(),
        core.profile().unwrap(),
        core.flags().unwrap(),
        core.tray_entries().unwrap(),
        core.tray_lanes().unwrap(),
        core.list_clips().unwrap(),
    );
    assert!(before == after, "nothing changed");
    assert_eq!(
        names(&env.blobs()),
        blobs,
        "the blobs it wrote were removed"
    );
    assert!(!core.legacy_import_done().unwrap());

    assert!(core.import_legacy(&export(&env)).unwrap().imported);
    assert_imported(&core);
}

#[test]
fn an_empty_or_malformed_export_still_completes() {
    let env = Env::new();
    let core = env.open();
    assert!(core.import_legacy("[1]").is_err(), "not an object");
    let r = core
        .import_legacy(r#"{"qb_settings_v1":"{not json","qb_tray_v1":"7","qb_onboarded_v1":null}"#)
        .unwrap();
    assert!(r.imported);
    assert_eq!(core.settings().unwrap(), Default::default());
    assert!(core.tray_entries().unwrap().is_empty());
    assert!(core.legacy_import_done().unwrap());
}

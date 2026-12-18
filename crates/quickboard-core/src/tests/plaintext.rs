//! No plaintext from any M1c feature anywhere on disk: after the migration,
//! the localStorage import and some fresh use, scan the data folder and the
//! temp folder for every known fixture string and image. (The migration
//! snapshots are the documented exception and live beside the data folder.)

use super::import::export;
use super::migration::{capture_png, full_fixture_env, receipt_png};
use super::{find_plaintext, png};
use crate::fakes::{FakeAuth, FakePasteboard};
use crate::files::to_data_url;
use crate::kv::ProfilePatch;

#[test]
fn nothing_readable_is_left_on_disk() {
    let env = full_fixture_env();
    let core = env.open();
    core.import_legacy(&export(&env)).unwrap();

    // Fresh use of every feature.
    let pb = FakePasteboard::new();
    core.poll_clipboard(&pb, None).unwrap();
    pb.copy_text("fresh clip: orbital pancake", &[]);
    core.poll_clipboard(&pb, Some("Fixture Editor"))
        .unwrap()
        .unwrap();
    let shot = png(60, 50, 20);
    pb.copy_image(&shot);
    core.poll_clipboard(&pb, None).unwrap().unwrap();
    core.tray_add_text(
        "fresh tray",
        "fresh tray: velvet anchor",
        false,
        Some("Fresh lane"),
        false,
    )
    .unwrap();
    let dropped = png(61, 20, 20);
    core.tray_add_data_url(
        &to_data_url("image/png", &dropped),
        "dropped-fixture.png",
        "dropped-fixture.png",
        None,
    )
    .unwrap();
    core.update_profile(ProfilePatch {
        status: Some(Some("Status: quiet meadow".into())),
        ..Default::default()
    })
    .unwrap();
    let secret = core
        .add_text_item("PIN", "Bank", "Personal", true, "unlocked secret 8812")
        .unwrap();
    core.copy_item(&secret, &FakeAuth::allow(), &pb).unwrap();
    core.poll_clipboard(&pb, None).unwrap();
    let tmp = core
        .tray_file_to_temp(&core.tray_entries().unwrap()[3].id)
        .unwrap();
    core.release_drag_files(&[tmp]);
    drop(core);

    let mut needles: Vec<Vec<u8>> = [
        // v0.2.5 data and its history
        "Wi-Fi password",
        "correct horse battery staple",
        "Zoë's report",
        "Side project",
        "Meetings",
        "Snippets",
        "Identity",
        "hello from the clipboard",
        "example.com/docs",
        "Safari",
        // the localStorage export
        "tray note: buy oat milk",
        "example.org/fixture-link",
        "Zoë Fixture",
        "Shipping v0.3.0",
        "legacy local clip",
        "Travel",
        "Errands",
        "Receipts",
        "Empty lane",
        "receipt-fixture",
        "briefcase",
        "suppressed secret value",
        // fresh use
        "orbital pancake",
        "Fixture Editor",
        "velvet anchor",
        "Fresh lane",
        "dropped-fixture",
        "quiet meadow",
        "unlocked secret 8812",
    ]
    .iter()
    .map(|s| s.as_bytes().to_vec())
    .collect();
    for img in [receipt_png(), capture_png(), shot, dropped] {
        needles.push(img[16..48].to_vec());
    }
    let refs: Vec<&[u8]> = needles.iter().map(|n| n.as_slice()).collect();
    let mut hits = find_plaintext(&env.data(), &refs);
    hits.extend(find_plaintext(&env.paths().temp_dir, &refs));
    assert!(hits.is_empty(), "plaintext on disk: {hits:#?}");
}

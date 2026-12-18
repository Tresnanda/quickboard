//! Clipboard history: one core-owned ring with a count and byte budget,
//! dedupe, labels and image numbering, removals that stick, and Quickboard's
//! own pasteboard writes skipped by change number.

use super::{find_plaintext, names, png, Env};
use crate::clips::{ClipKind, ClipLimits};
use crate::fakes::{FakeAuth, FakePasteboard};
use crate::kv::SettingsPatch;
use crate::Core;

/// A core with history on and the watcher primed (first poll seen).
fn watching(env: &Env, pb: &FakePasteboard) -> Core {
    let core = env.open();
    core.update_settings(SettingsPatch {
        clipboard_history: Some(true),
        ..Default::default()
    })
    .unwrap();
    assert_eq!(core.poll_clipboard(pb, None).unwrap(), None);
    core
}

fn values(core: &Core) -> Vec<String> {
    core.list_clips()
        .unwrap()
        .into_iter()
        .map(|c| c.value.unwrap_or(c.label))
        .collect()
}

#[test]
fn nothing_is_recorded_while_history_is_off_or_from_before_it_was_on() {
    let env = Env::new();
    let core = env.open();
    let pb = FakePasteboard::new();
    pb.copy_text("before", &[]);
    assert_eq!(core.poll_clipboard(&pb, None).unwrap(), None);
    core.update_settings(SettingsPatch {
        clipboard_history: Some(true),
        ..Default::default()
    })
    .unwrap();
    assert_eq!(
        core.poll_clipboard(&pb, None).unwrap(),
        None,
        "pre-existing"
    );
    pb.copy_text("after", &[]);
    assert!(core.poll_clipboard(&pb, None).unwrap().is_some());
    assert_eq!(values(&core), ["after"]);
}

#[test]
fn copies_are_labelled_newest_first_and_immediate_repeats_skipped() {
    let env = Env::new();
    let pb = FakePasteboard::new();
    let core = watching(&env, &pb);
    pb.copy_text("https://www.example.com/x", &[]);
    core.poll_clipboard(&pb, Some("Safari")).unwrap().unwrap();
    pb.copy_text("https://www.example.com/x", &[]);
    assert_eq!(
        core.poll_clipboard(&pb, Some("Safari")).unwrap(),
        None,
        "repeat"
    );
    pb.copy_text("https://www.example.com/x", &[]);
    assert!(
        core.poll_clipboard(&pb, Some("Notes")).unwrap().is_some(),
        "other app"
    );
    pb.copy_text("\n  second line first  \nmore", &[]);
    core.poll_clipboard(&pb, None).unwrap().unwrap();

    let clips = core.list_clips().unwrap();
    assert_eq!(clips.len(), 3);
    assert_eq!(clips[0].label, "second line first");
    assert_eq!(clips[1].label, "example.com");
    assert!(clips[1].is_url && clips[2].is_url);
    assert_eq!(clips[1].source_app.as_deref(), Some("Notes"));
    assert_eq!(clips[2].source_app.as_deref(), Some("Safari"));
    assert!(clips[0].captured_at >= clips[2].captured_at);
}

#[test]
fn concealed_copies_are_skipped() {
    let env = Env::new();
    let pb = FakePasteboard::new();
    let core = watching(&env, &pb);
    pb.copy_text("hunter2", &["org.nspasteboard.ConcealedType"]);
    assert_eq!(core.poll_clipboard(&pb, None).unwrap(), None);
    assert!(core.list_clips().unwrap().is_empty());
}

#[test]
fn quickboards_own_writes_are_skipped_by_change_number_not_value() {
    let env = Env::new();
    let pb = FakePasteboard::new();
    let core = watching(&env, &pb);
    let id = core
        .add_text_item("PIN", "Bank", "Personal", true, "4321")
        .unwrap();
    core.copy_item(&id, &FakeAuth::allow(), &pb).unwrap();
    assert_eq!(core.poll_clipboard(&pb, None).unwrap(), None);
    core.write_text_to_pasteboard(&pb, "pasted by quickboard")
        .unwrap();
    assert_eq!(core.poll_clipboard(&pb, None).unwrap(), None);
    assert!(core.list_clips().unwrap().is_empty());

    // The same value copied by the user later is history again: nothing
    // about the value was remembered.
    pb.copy_text("4321", &[]);
    assert!(core.poll_clipboard(&pb, None).unwrap().is_some());
    assert_eq!(values(&core), ["4321"]);

    // A Confidential copy still needs the gate.
    assert!(core
        .copy_item(&id, &FakeAuth::deny("cancelled"), &pb)
        .is_err());
}

#[test]
fn the_ring_is_bounded_by_count_and_by_bytes() {
    let env = Env::new();
    let pb = FakePasteboard::new();
    let core = watching(&env, &pb);
    core.set_clip_limits(ClipLimits {
        max_count: 3,
        max_bytes: 1000,
    })
    .unwrap();
    for i in 0..5 {
        pb.copy_text(&format!("clip {i}"), &[]);
        core.poll_clipboard(&pb, None).unwrap().unwrap();
    }
    assert_eq!(values(&core), ["clip 4", "clip 3", "clip 2"]);

    core.set_clip_limits(ClipLimits {
        max_count: 100,
        max_bytes: 30,
    })
    .unwrap();
    pb.copy_text(&"x".repeat(20), &[]);
    core.poll_clipboard(&pb, None).unwrap().unwrap();
    assert_eq!(
        values(&core),
        ["x".repeat(20), "clip 4".to_string()],
        "26 bytes kept"
    );
    pb.copy_text(&"y".repeat(31), &[]);
    assert_eq!(
        core.poll_clipboard(&pb, None).unwrap(),
        None,
        "too big on its own"
    );
    assert_eq!(core.list_clips().unwrap().len(), 2);
}

#[test]
fn image_clips_are_numbered_thumbnailed_deduped_and_encrypted() {
    let env = Env::new();
    let pb = FakePasteboard::new();
    let core = watching(&env, &pb);
    let a = png(1, 300, 120);
    let b = png(2, 40, 40);
    pb.copy_image(&a);
    let first = core.poll_clipboard(&pb, Some("Preview")).unwrap().unwrap();
    pb.copy_image(&a);
    assert_eq!(
        core.poll_clipboard(&pb, Some("Preview")).unwrap(),
        None,
        "same pixels"
    );
    pb.copy_image(&b);
    core.poll_clipboard(&pb, Some("Preview")).unwrap().unwrap();

    let clips = core.list_clips().unwrap();
    assert_eq!(clips[0].label, "Pasted image 2");
    assert_eq!(clips[1].label, "Pasted image 1");
    assert!(clips
        .iter()
        .all(|c| c.kind == ClipKind::Image && c.has_image && c.has_thumb));
    assert_eq!(
        core.clip_image(&first).unwrap(),
        ("image/png".to_string(), a.clone())
    );
    let (mime, thumb) = core.clip_thumbnail(&first).unwrap();
    assert_eq!(mime, "image/png");
    assert!(thumb.len() < a.len());
    assert_eq!(names(&env.blobs()).len(), 4, "image + thumbnail each");
    assert!(find_plaintext(&env.data(), &[&a[30..60], &b[30..60]]).is_empty());

    // Numbering continues across sessions.
    drop(core);
    let core = env.open();
    assert_eq!(core.poll_clipboard(&pb, None).unwrap(), None);
    pb.copy_image(&png(3, 8, 8));
    core.poll_clipboard(&pb, None).unwrap().unwrap();
    assert_eq!(core.list_clips().unwrap()[0].label, "Pasted image 3");
}

#[test]
fn pasting_a_clip_back_is_not_recorded_again() {
    let env = Env::new();
    let pb = FakePasteboard::new();
    let core = watching(&env, &pb);
    pb.copy_image(&png(4, 10, 10));
    let img = core.poll_clipboard(&pb, None).unwrap().unwrap();
    pb.copy_text("words", &[]);
    let txt = core.poll_clipboard(&pb, None).unwrap().unwrap();
    core.copy_clip(&img, &pb).unwrap();
    assert_eq!(core.poll_clipboard(&pb, None).unwrap(), None);
    core.copy_clip(&txt, &pb).unwrap();
    assert_eq!(core.poll_clipboard(&pb, None).unwrap(), None);
    assert_eq!(core.list_clips().unwrap().len(), 2);
}

#[test]
fn a_removed_clip_stays_removed_until_restored() {
    let env = Env::new();
    let pb = FakePasteboard::new();
    let core = watching(&env, &pb);
    for v in ["one", "two", "three"] {
        pb.copy_text(v, &[]);
        core.poll_clipboard(&pb, None).unwrap().unwrap();
    }
    let ids: Vec<String> = core
        .list_clips()
        .unwrap()
        .into_iter()
        .map(|c| c.id)
        .collect();
    core.remove_clips(&[ids[1].clone()]).unwrap();
    assert_eq!(values(&core), ["three", "one"]);

    // Another window adding a clip can't bring it back.
    pb.copy_text("four", &[]);
    core.poll_clipboard(&pb, None).unwrap().unwrap();
    assert_eq!(values(&core), ["four", "three", "one"]);

    // Undo restores it in place.
    core.restore_clips(&[ids[1].clone()]).unwrap();
    assert_eq!(values(&core), ["four", "three", "two", "one"]);

    // Clear since a cutoff, then everything; reopening purges what was removed.
    let cut = core.list_clips().unwrap()[0].captured_at;
    let removed = core.clear_clips(Some(cut)).unwrap();
    assert!(!removed.is_empty() && !values(&core).contains(&"four".to_string()));
    let all = core.clear_clips(None).unwrap();
    assert!(core.list_clips().unwrap().is_empty());
    core.restore_clips(&all).unwrap();
    assert!(!core.list_clips().unwrap().is_empty());
    core.clear_clips(None).unwrap();
    drop(core);
    let core = env.open();
    assert!(core.list_clips().unwrap().is_empty());
    let n: i64 = {
        drop(core);
        env.db()
            .query_row("SELECT COUNT(*) FROM clips", [], |r| r.get(0))
            .unwrap()
    };
    assert_eq!(n, 0, "removed rows are purged on open");
}

#[test]
fn an_image_clip_drags_out_through_a_temp_file() {
    let env = Env::new();
    let pb = FakePasteboard::new();
    let core = watching(&env, &pb);
    let img = png(5, 12, 12);
    pb.copy_image(&img);
    let id = core.poll_clipboard(&pb, None).unwrap().unwrap();
    let p = core.clip_to_temp(&id).unwrap();
    assert!(p.ends_with("Pasted image 1.png"), "{p}");
    assert_eq!(std::fs::read(&p).unwrap(), img);
    assert_eq!(core.release_drag_files(std::slice::from_ref(&p)), 1);
    assert!(!std::path::Path::new(&p).exists());
}

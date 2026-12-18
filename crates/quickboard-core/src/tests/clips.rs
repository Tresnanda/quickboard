//! P0-2: Clipboard history writes are atomic, and an unreadable history file
//! is set aside, never overwritten.

use super::{names, Env};
use crate::failpoint;

const A: &str = r#"[{"id":"a","kind":"text","value":"first","label":"first","ts":1}]"#;
const B: &str = r#"[{"id":"b","kind":"text","value":"second","label":"second","ts":2}]"#;

#[test]
fn history_round_trips_encrypted() {
    let env = Env::new();
    let core = env.open();
    assert_eq!(core.load_clip_history().unwrap(), "[]");
    core.save_clip_history(A).unwrap();
    assert_eq!(core.load_clip_history().unwrap(), A);
    let on_disk = std::fs::read(env.data().join("clips.enc")).unwrap();
    assert!(!String::from_utf8_lossy(&on_disk).contains("first"));
}

#[test]
fn an_interrupted_write_leaves_the_previous_file_intact() {
    let env = Env::new();
    let core = env.open();
    core.save_clip_history(A).unwrap();

    failpoint::arm(failpoint::ATOMIC_WRITE_MID);
    assert!(core.save_clip_history(B).is_err());
    failpoint::disarm();

    assert_eq!(core.load_clip_history().unwrap(), A);
    let leftovers: Vec<_> = names(&env.data())
        .into_iter()
        .filter(|n| n.starts_with(".clips.enc.tmp-"))
        .collect();
    assert_eq!(leftovers.len(), 1, "the crash left its temp file");

    drop(core);
    let core = env.open();
    assert!(
        !names(&env.data())
            .iter()
            .any(|n| n.starts_with(".clips.enc.tmp-")),
        "the startup sweep removes it"
    );
    assert_eq!(core.load_clip_history().unwrap(), A);
}

#[test]
fn an_undecryptable_file_is_set_aside_not_overwritten() {
    let env = Env::new();
    let core = env.open();
    core.save_clip_history(A).unwrap();
    let garbage = b"QBF\x02 definitely not a ciphertext".to_vec();
    std::fs::write(env.data().join("clips.enc"), &garbage).unwrap();

    let err = core.load_clip_history().unwrap_err();
    assert!(err.contains("set aside"), "{err}");
    assert!(!env.data().join("clips.enc").exists());
    let aside: Vec<_> = names(&env.data())
        .into_iter()
        .filter(|n| n.starts_with("clips.enc.corrupt-"))
        .collect();
    assert_eq!(aside.len(), 1);
    assert_eq!(std::fs::read(env.data().join(&aside[0])).unwrap(), garbage);

    // The next save starts a fresh file and leaves the set-aside one alone.
    core.save_clip_history(B).unwrap();
    assert_eq!(core.load_clip_history().unwrap(), B);
    assert_eq!(std::fs::read(env.data().join(&aside[0])).unwrap(), garbage);
}

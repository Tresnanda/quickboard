//! Core tells subscribers what changed after each committed write.

use std::sync::{Arc, Mutex};

use super::Env;
use crate::events::Change;
use crate::kv::SettingsPatch;
use crate::Core;

fn recorder(core: &Core) -> Arc<Mutex<Vec<String>>> {
    let seen = Arc::new(Mutex::new(Vec::new()));
    let s = seen.clone();
    core.subscribe(move |c: &Change| s.lock().unwrap().push(c.name().to_string()));
    seen
}

#[test]
fn every_kind_of_write_is_announced() {
    let env = Env::new();
    let core = env.open();
    let seen = recorder(&core);
    let id = core.add_text_item("a", "b", "c", false, "d").unwrap();
    core.tray_add_text("t", "t", false, None, false).unwrap();
    core.update_settings(SettingsPatch::default()).unwrap();
    core.clear_clips(None).unwrap();
    core.set_appearance(crate::OwnerKind::Item, &id, &Default::default())
        .unwrap();
    assert_eq!(
        *seen.lock().unwrap(),
        [
            "items",
            "taxonomy",
            "tray",
            "settings",
            "clips",
            "appearance"
        ]
    );
}

#[test]
fn a_failed_write_announces_nothing_and_listeners_may_call_back_in() {
    let env = Env::new();
    let core = Arc::new(env.open());
    let seen = recorder(&core);
    assert!(core.set_pinned("nope", true).is_err());
    assert!(seen.lock().unwrap().is_empty());

    let weak = Arc::downgrade(&core);
    let counted = Arc::new(Mutex::new(0usize));
    let c = counted.clone();
    core.subscribe(move |_| {
        if let Some(core) = weak.upgrade() {
            *c.lock().unwrap() = core.list_items().unwrap().len();
        }
    });
    core.add_text_item("a", "b", "c", false, "d").unwrap();
    assert_eq!(
        *counted.lock().unwrap(),
        1,
        "the store is unlocked when listeners run"
    );
    let payload = serde_json::to_value(Change::Items {
        ids: vec!["x".into()],
    })
    .unwrap();
    assert_eq!(payload, serde_json::json!({"kind": "items", "ids": ["x"]}));
}

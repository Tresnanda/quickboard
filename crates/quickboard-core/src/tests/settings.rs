//! Settings, profile and flags: typed, patched, encrypted, persistent.

use super::{find_plaintext, Env};
use crate::kv::{Density, FlagsPatch, Profile, ProfilePatch, Settings, SettingsPatch};

#[test]
fn defaults_match_the_old_frontend() {
    let env = Env::new();
    let core = env.open();
    let s = core.settings().unwrap();
    assert_eq!(s, Settings::default());
    let json = serde_json::to_value(&s).unwrap();
    assert_eq!(
        json,
        serde_json::json!({
            "confirmDelete": true, "defaultEnvironment": null, "reduceMotion": false,
            "density": "comfortable", "autoHideSeconds": 15, "lockOnBlur": true,
            "soundEffects": true, "clipboardHistory": false
        })
    );
    assert_eq!(core.profile().unwrap(), Profile::default());
    assert_eq!(core.profile().unwrap().name, "you");
    assert!(!core.flags().unwrap().onboarded);
}

#[test]
fn patches_change_only_their_fields_and_persist_encrypted() {
    let env = Env::new();
    let core = env.open();
    let patch: SettingsPatch =
        serde_json::from_str(r#"{"density":"compact","defaultEnvironment":"Work Zone"}"#).unwrap();
    core.update_settings(patch).unwrap();
    core.update_settings(SettingsPatch {
        clipboard_history: Some(true),
        ..Default::default()
    })
    .unwrap();
    core.update_profile(ProfilePatch {
        name: Some("Ada Fixture".into()),
        status: Some(Some("Heads down".into())),
        ..Default::default()
    })
    .unwrap();
    core.update_flags(FlagsPatch {
        onboarded: Some(true),
        recovery_nudged: Some(true),
        ..Default::default()
    })
    .unwrap();
    assert!(core.clipboard_history_enabled());
    drop(core);

    let core = env.open();
    let s = core.settings().unwrap();
    assert_eq!(s.density, Density::Compact);
    assert_eq!(s.default_environment.as_deref(), Some("Work Zone"));
    assert!(s.clipboard_history && s.confirm_delete);
    assert!(core.clipboard_history_enabled(), "read at open");
    let p = core.profile().unwrap();
    assert_eq!(
        (p.name.as_str(), p.status.as_deref()),
        ("Ada Fixture", Some("Heads down"))
    );
    let cleared: ProfilePatch = serde_json::from_str(r#"{"status":null}"#).unwrap();
    assert_eq!(core.update_profile(cleared).unwrap().status, None);
    let f = core.flags().unwrap();
    assert!(f.onboarded && f.recovery_nudged && !f.welcomed);
    drop(core);
    let hits = find_plaintext(&env.data(), &[b"Ada Fixture", b"Work Zone", b"compact"]);
    assert!(hits.is_empty(), "{hits:?}");
}

#[test]
fn the_tauri_cutover_flag_defaults_off_and_persists() {
    // Flags rows written before the field existed (v0.3.0) read it as false.
    let old: crate::kv::Flags = serde_json::from_str(
        r#"{"onboarded":true,"welcomed":true,"traySeen":false,"recoveryNudged":false}"#,
    )
    .unwrap();
    assert!(old.onboarded && !old.tauri_cutover);

    let env = Env::new();
    let core = env.open();
    assert!(!core.flags().unwrap().tauri_cutover);
    let f = core
        .update_flags(FlagsPatch {
            tauri_cutover: Some(true),
            ..Default::default()
        })
        .unwrap();
    assert!(
        f.tauri_cutover && !f.onboarded,
        "only its own field changes"
    );
    drop(core);
    let core = env.open();
    assert!(core.flags().unwrap().tauri_cutover);
    let json = serde_json::to_value(core.flags().unwrap()).unwrap();
    assert_eq!(json["tauriCutover"], serde_json::json!(true));
}

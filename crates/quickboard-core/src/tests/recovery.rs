//! The recovery key: a code made once (Touch ID first) restores the DEK on a
//! Mac whose keychain lost it; a wrong code or an old code does not.

use super::{tree, Env};
use crate::fakes::{FakeAuth, MemKeys};
use crate::{Core, OpenError, RecoveryError};

/// A folder with one Confidential Item and a recovery code, and the same
/// folder seen from a Mac whose keychain lost the key.
fn saved_then_lost() -> (Env, String, String) {
    let env = Env::new();
    let core = env.open();
    let id = core
        .add_text_item("PIN", "Bank", "Personal", true, "4321")
        .unwrap();
    let code = core.create_recovery_key(&FakeAuth::allow()).unwrap();
    drop(core);
    let lost = Env {
        root: env.root,
        keys: MemKeys::empty(),
    };
    (lost, code, id)
}

#[test]
fn a_saved_code_restores_the_key_and_every_item_opens() {
    let (env, code, id) = saved_then_lost();
    assert!(matches!(env.try_open(), Err(OpenError::Recovery)));
    let before = tree(env.root.path());

    Core::restore_from_recovery_key(&env.paths(), &env.keys, &code).unwrap();
    assert_eq!(env.keys.store_calls(), 1);
    assert_eq!(tree(env.root.path()), before, "restore writes no data");

    let core = env.open();
    assert_eq!(
        core.get_text_value(&id, &FakeAuth::allow()).unwrap(),
        "4321"
    );
    // Typed loosely: lowercase, spaces instead of dashes.
    let loose = code.to_lowercase().replace('-', " ");
    drop(core);
    let again = Env {
        root: env.root,
        keys: MemKeys::empty(),
    };
    Core::restore_from_recovery_key(&again.paths(), &again.keys, &loose).unwrap();
    again.open();
}

#[test]
fn a_wrong_code_or_a_typo_changes_nothing() {
    let (env, code, _) = saved_then_lost();
    let other = crate::recovery::generate_code();
    let err = Core::restore_from_recovery_key(&env.paths(), &env.keys, &other).unwrap_err();
    assert!(matches!(err, RecoveryError::WrongCode), "{err}");

    let mut typo: Vec<char> = code.chars().collect();
    typo[0] = if typo[0] == 'A' { 'B' } else { 'A' };
    let typo: String = typo.into_iter().collect();
    let err = Core::restore_from_recovery_key(&env.paths(), &env.keys, &typo).unwrap_err();
    assert!(matches!(err, RecoveryError::Typo), "{err}");

    assert_eq!(env.keys.store_calls(), 0);
    assert!(matches!(env.try_open(), Err(OpenError::Recovery)));
}

#[test]
fn regenerating_invalidates_the_old_code() {
    let env = Env::new();
    let core = env.open();
    let first = core.create_recovery_key(&FakeAuth::allow()).unwrap();
    let second = core.create_recovery_key(&FakeAuth::allow()).unwrap();
    assert_ne!(first, second);
    drop(core);
    let lost = Env {
        root: env.root,
        keys: MemKeys::empty(),
    };
    let err = Core::restore_from_recovery_key(&lost.paths(), &lost.keys, &first).unwrap_err();
    assert!(matches!(err, RecoveryError::WrongCode), "{err}");
    Core::restore_from_recovery_key(&lost.paths(), &lost.keys, &second).unwrap();
    lost.open();
}

#[test]
fn making_a_code_needs_the_authorizer_and_saved_needs_confirming() {
    let env = Env::new();
    let core = env.open();
    let s = core.recovery_status().unwrap();
    assert!(!s.created && !s.saved);

    let deny = FakeAuth::deny("cancelled");
    assert_eq!(core.create_recovery_key(&deny).unwrap_err(), "cancelled");
    assert!(!core.recovery_status().unwrap().created);
    assert!(core.confirm_recovery_key().is_err(), "nothing to confirm");

    core.create_recovery_key(&FakeAuth::allow()).unwrap();
    let s = core.recovery_status().unwrap();
    assert!(s.created && !s.saved && s.created_at.is_some());
    assert!(core.confirm_recovery_key().unwrap().saved);
    // A new code must be confirmed again.
    core.create_recovery_key(&FakeAuth::allow()).unwrap();
    assert!(!core.recovery_status().unwrap().saved);
}

#[test]
fn no_saved_code_or_a_present_key_is_refused() {
    let env = Env::new();
    env.open()
        .add_text_item("n", "c", "Personal", false, "v")
        .unwrap();
    let lost = Env {
        root: env.root,
        keys: MemKeys::empty(),
    };
    let code = crate::recovery::generate_code();
    let err = Core::restore_from_recovery_key(&lost.paths(), &lost.keys, &code).unwrap_err();
    assert!(matches!(err, RecoveryError::NoRecoveryKey), "{err}");

    // A different key in the provider is never overwritten.
    let (env, code, _) = saved_then_lost();
    let other = Env {
        root: env.root,
        keys: MemKeys::with_key([9u8; 32]),
    };
    let err = Core::restore_from_recovery_key(&other.paths(), &other.keys, &code).unwrap_err();
    assert!(matches!(err, RecoveryError::KeyPresent), "{err}");
    assert_eq!(other.keys.stored(), Some([9u8; 32]));
}

#[test]
fn the_database_holds_no_code_or_key_in_the_clear() {
    let env = Env::new();
    let core = env.open();
    let code = core.create_recovery_key(&FakeAuth::allow()).unwrap();
    drop(core);
    let key = env.keys.stored().unwrap();
    let canonical = code.replace('-', "");
    let hits = super::find_plaintext(&env.data(), &[canonical.as_bytes(), code.as_bytes(), &key]);
    assert!(hits.is_empty(), "{hits:?}");
}

#[test]
fn a_typed_code_is_checked_instantly_without_the_data() {
    let code = crate::recovery::generate_code();
    let check = crate::recovery::check_code;
    check(&code).unwrap();
    check(&code.to_lowercase().replace('-', " ")).unwrap();
    // One wrong symbol, one missing, or one too many is a typo.
    let mut typo: Vec<char> = code.chars().collect();
    typo[0] = if typo[0] == 'A' { 'B' } else { 'A' };
    let typo: String = typo.into_iter().collect();
    assert!(matches!(check(&typo), Err(RecoveryError::Typo)));
    assert!(matches!(
        check(&code[..code.len() - 1]),
        Err(RecoveryError::Typo)
    ));
    assert!(matches!(
        check(&format!("{}0", code.as_str())),
        Err(RecoveryError::Typo)
    ));
    assert_eq!(crate::recovery::CODE_LEN, 28);
    assert_eq!(code.replace('-', "").len(), crate::recovery::CODE_LEN);
}

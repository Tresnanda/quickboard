//! P0-7: editing a Confidential item, or clearing its flag, needs the
//! authorizer; a denied prompt changes nothing.

use super::{names, tree, Env};
use crate::fakes::FakeAuth;

#[test]
fn clearing_the_flag_or_editing_a_confidential_text_item_is_gated() {
    let env = Env::new();
    let core = env.open();
    let id = core
        .add_text_item("PIN", "Bank", "Personal", true, "1234")
        .unwrap();
    drop(core);
    let before = tree(&env.data());
    let core = env.open();

    // Clear the flag, and edit label, place and value: all refused.
    let deny = FakeAuth::deny("cancelled");
    let err = core
        .update_item(
            &id,
            "Not secret",
            "Misc",
            "Work",
            false,
            Some("0000"),
            &deny,
        )
        .unwrap_err();
    assert_eq!(err, "cancelled", "the authorizer's message, verbatim");
    let deny2 = FakeAuth::deny("cancelled");
    assert!(core
        .update_item(&id, "PIN", "Bank", "Personal", true, Some("0000"), &deny2)
        .is_err());
    assert_eq!((deny.calls(), deny2.calls()), (1, 1));

    let it = &core.list_items().unwrap()[0];
    assert!(it.confidential);
    assert_eq!(
        (
            it.label.as_str(),
            it.category.as_str(),
            it.environment.as_str()
        ),
        ("PIN", "Bank", "Personal")
    );
    assert!(core.get_text_value(&id, &FakeAuth::deny("no")).is_err());
    assert_eq!(
        core.get_text_value(&id, &FakeAuth::allow()).unwrap(),
        "1234"
    );
    drop(core);
    assert_eq!(tree(&env.data()), before, "nothing on disk changed");

    // Allowed, the same edit goes through, and asks once.
    let core = env.open();
    let allow = FakeAuth::allow();
    core.update_item(
        &id,
        "Not secret",
        "Misc",
        "Work",
        false,
        Some("0000"),
        &allow,
    )
    .unwrap();
    assert_eq!(allow.calls(), 1);
    assert!(!core.list_items().unwrap()[0].confidential);
    assert_eq!(
        core.get_text_value(&id, &FakeAuth::deny("unused")).unwrap(),
        "0000"
    );
}

/// The File edit sheet sends `value = None`; unticking Confidential must not
/// make the file readable without Touch ID.
#[test]
fn a_confidential_file_cannot_be_made_readable_without_the_authorizer() {
    let env = Env::new();
    let core = env.open();
    let bytes = super::pattern(4, 70_000);
    let src = env.source_file("passport.png", &bytes);
    let id = core
        .add_file_item("Passport", "Docs", "Personal", true, &src)
        .unwrap();
    let blobs = names(&env.blobs());

    let deny = FakeAuth::deny("cancelled");
    assert!(core
        .update_item(&id, "Passport", "Docs", "Personal", false, None, &deny)
        .is_err());
    assert!(core.list_items().unwrap()[0].confidential);
    assert_eq!(core.list_items().unwrap()[0].mime, None);
    assert_eq!(names(&env.blobs()), blobs, "the blob was not re-encrypted");
    assert!(core.read_image(&id, &FakeAuth::deny("no")).is_err());
    assert!(core.file_to_temp(&id, &FakeAuth::deny("no")).is_err());
    assert_eq!(core.read_image(&id, &FakeAuth::allow()).unwrap(), bytes);
}

#[test]
fn ordinary_items_and_making_an_item_confidential_never_prompt() {
    let env = Env::new();
    let core = env.open();
    let id = core
        .add_text_item("Wi-Fi", "Home", "Personal", false, "hunter2")
        .unwrap();
    let never = FakeAuth::deny("must not be asked");
    core.update_item(
        &id,
        "Wi-Fi",
        "Home",
        "Personal",
        false,
        Some("hunter3"),
        &never,
    )
    .unwrap();
    core.update_item(&id, "Wi-Fi", "Home", "Personal", true, None, &never)
        .unwrap();
    assert_eq!(never.calls(), 0);
    assert!(core.list_items().unwrap()[0].confidential);
}

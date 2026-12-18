//! Environments and Categories are rows with ids and encrypted names;
//! create, rename and delete (with reassignment) are one transaction each.

use super::{cat_id, cat_names, env_id, env_names, find_plaintext, Env};
use crate::appearance::{AppearancePatch, OwnerKind};
use crate::failpoint;
use crate::kv::SettingsPatch;

fn pair(e: &str, c: &str) -> (String, String) {
    (e.to_string(), c.to_string())
}

#[test]
fn items_are_placed_by_name_into_rows_with_ids() {
    let env = Env::new();
    let core = env.open();
    let a = core
        .add_text_item("a", "Bills", "Personal", false, "1")
        .unwrap();
    core.add_text_item("b", "Bills", "Work", false, "2")
        .unwrap();
    core.add_text_item("c", "Trips", "Work", false, "3")
        .unwrap();
    core.add_text_item("d", "Bills", "Work", false, "4")
        .unwrap();

    assert_eq!(env_names(&core), ["Personal", "Work"], "creation order");
    assert_eq!(
        cat_names(&core),
        [
            pair("Personal", "Bills"),
            pair("Work", "Bills"),
            pair("Work", "Trips")
        ]
    );
    let item = core
        .list_items()
        .unwrap()
        .into_iter()
        .find(|i| i.id == a)
        .unwrap();
    assert_eq!(item.environment_id, env_id(&core, "Personal"));
    assert_eq!(item.category_id, cat_id(&core, "Personal", "Bills"));
    assert_eq!(
        (item.category.as_str(), item.environment.as_str()),
        ("Bills", "Personal")
    );

    // Moving an Item to another Environment keeps its Category's name.
    core.set_environment(&a, "Home").unwrap();
    assert!(cat_names(&core).contains(&pair("Home", "Bills")));
    let item = core
        .list_items()
        .unwrap()
        .into_iter()
        .find(|i| i.id == a)
        .unwrap();
    assert_eq!(
        (item.category.as_str(), item.environment.as_str()),
        ("Bills", "Home")
    );
}

#[test]
fn names_are_not_plaintext_on_disk() {
    let env = Env::new();
    let core = env.open();
    core.add_text_item("a", "Quarterly taxes", "Side hustle", false, "1")
        .unwrap();
    core.create_environment("Secret garden").unwrap();
    drop(core);
    let hits = find_plaintext(
        &env.data(),
        &[b"Quarterly taxes", b"Side hustle", b"Secret garden"],
    );
    assert!(hits.is_empty(), "{hits:?}");
}

#[test]
fn environments_are_created_empty_and_unique_ignoring_case() {
    let env = Env::new();
    let core = env.open();
    let id = core.create_environment("  Travel ").unwrap();
    assert_eq!(env_names(&core), ["Travel"]);
    assert!(core
        .create_environment("travel")
        .unwrap_err()
        .contains("already exists"));
    assert!(core.create_environment("   ").is_err());
    core.add_text_item("a", "x", "Work", false, "1").unwrap();
    assert!(core
        .rename_environment(&id, "WORK")
        .unwrap_err()
        .contains("already exists"));
    core.rename_environment(&id, "Trips").unwrap();
    assert_eq!(env_names(&core), ["Trips", "Work"]);
    drop(core);
    assert_eq!(
        env_names(&env.open()),
        ["Trips", "Work"],
        "an empty one survives"
    );
}

#[test]
fn renaming_an_environment_keeps_its_items_and_the_default_setting() {
    let env = Env::new();
    let core = env.open();
    core.add_text_item("a", "Bills", "Work", false, "1")
        .unwrap();
    core.update_settings(SettingsPatch {
        default_environment: Some(Some("Work".into())),
        ..Default::default()
    })
    .unwrap();
    core.rename_environment(&env_id(&core, "Work"), "Job")
        .unwrap();
    let it = &core.list_items().unwrap()[0];
    assert_eq!(
        (it.environment.as_str(), it.category.as_str()),
        ("Job", "Bills")
    );
    assert_eq!(
        core.settings().unwrap().default_environment.as_deref(),
        Some("Job")
    );
}

#[test]
fn deleting_an_environment_moves_items_and_merges_categories() {
    let env = Env::new();
    let core = env.open();
    let a = core
        .add_text_item("a", "Bills", "Work", false, "1")
        .unwrap();
    let b = core
        .add_text_item("b", "Trips", "Work", false, "2")
        .unwrap();
    core.add_text_item("c", "Bills", "Personal", false, "3")
        .unwrap();
    let work_bills = cat_id(&core, "Work", "Bills");
    core.set_appearance(
        OwnerKind::Category,
        &work_bills,
        &AppearancePatch {
            tint: Some(Some("rose".into())),
            ..Default::default()
        },
    )
    .unwrap();
    core.update_settings(SettingsPatch {
        default_environment: Some(Some("Work".into())),
        ..Default::default()
    })
    .unwrap();

    core.delete_environment(&env_id(&core, "Work"), "Personal")
        .unwrap();
    assert_eq!(env_names(&core), ["Personal"]);
    assert_eq!(
        cat_names(&core),
        [pair("Personal", "Bills"), pair("Personal", "Trips")]
    );
    let items = core.list_items().unwrap();
    for id in [&a, &b] {
        assert_eq!(
            items.iter().find(|i| &i.id == id).unwrap().environment,
            "Personal"
        );
    }
    let bills = cat_id(&core, "Personal", "Bills");
    assert_eq!(
        core.appearance(OwnerKind::Category, &bills)
            .unwrap()
            .tint
            .as_deref(),
        Some("rose"),
        "the merged folder keeps the deleted one's look"
    );
    assert_eq!(core.settings().unwrap().default_environment, None);
    assert!(core
        .list_appearance()
        .unwrap()
        .iter()
        .all(|a| a.id != work_bills));
}

#[test]
fn deleting_an_empty_environment_drops_its_categories_and_creates_nothing() {
    let env = Env::new();
    let core = env.open();
    let id = core
        .add_text_item("a", "Bills", "Work", false, "1")
        .unwrap();
    core.delete_item(&id).unwrap();
    let travel = core.create_environment("Travel").unwrap();
    core.set_appearance(
        OwnerKind::Environment,
        &travel,
        &AppearancePatch {
            icon: Some(Some("globe".into())),
            ..Default::default()
        },
    )
    .unwrap();
    core.delete_environment(&env_id(&core, "Work"), "Personal")
        .unwrap();
    core.delete_environment(&travel, "Personal").unwrap();
    assert!(env_names(&core).is_empty(), "no Personal was needed");
    assert!(cat_names(&core).is_empty());
    assert!(core.list_appearance().unwrap().is_empty());
}

#[test]
fn renaming_categories_across_environments_merges_onto_existing_names() {
    let env = Env::new();
    let core = env.open();
    core.add_text_item("a", "Bills", "Work", false, "1")
        .unwrap();
    core.add_text_item("b", "Bills", "Personal", false, "2")
        .unwrap();
    core.add_text_item("c", "Invoices", "Work", false, "3")
        .unwrap();
    let ids = [
        cat_id(&core, "Work", "Bills"),
        cat_id(&core, "Personal", "Bills"),
    ];
    core.set_appearance(
        OwnerKind::Category,
        &ids[0],
        &AppearancePatch {
            icon: Some(Some("star".into())),
            ..Default::default()
        },
    )
    .unwrap();
    let invoices = cat_id(&core, "Work", "Invoices");
    core.set_appearance(
        OwnerKind::Category,
        &invoices,
        &AppearancePatch {
            tint: Some(Some("sky".into())),
            ..Default::default()
        },
    )
    .unwrap();

    core.rename_categories(&ids, "Invoices").unwrap();
    assert_eq!(
        cat_names(&core),
        [pair("Work", "Invoices"), pair("Personal", "Invoices")]
    );
    let a = core.appearance(OwnerKind::Category, &invoices).unwrap();
    assert_eq!(
        (a.tint.as_deref(), a.icon.as_deref()),
        (Some("sky"), Some("star")),
        "the renamed folder's look is laid over the target's"
    );
    assert!(core
        .list_items()
        .unwrap()
        .iter()
        .all(|i| i.category == "Invoices"));
}

#[test]
fn deleting_categories_moves_items_to_uncategorized_and_drops_their_look() {
    let env = Env::new();
    let core = env.open();
    core.add_text_item("a", "Trips", "Work", false, "1")
        .unwrap();
    core.add_text_item("b", "Trips", "Personal", false, "2")
        .unwrap();
    let trips = cat_id(&core, "Work", "Trips");
    core.set_cover(
        OwnerKind::Category,
        &trips,
        Some(&crate::files::to_data_url("image/png", b"COVERBYTES")),
    )
    .unwrap();
    let blobs_before = super::names(&env.blobs()).len();
    core.delete_categories(std::slice::from_ref(&trips))
        .unwrap();
    assert_eq!(
        cat_names(&core),
        [pair("Work", "Uncategorized"), pair("Personal", "Trips")]
    );
    assert!(core.list_appearance().unwrap().is_empty());
    assert_eq!(
        super::names(&env.blobs()).len(),
        blobs_before - 1,
        "the cover blob goes"
    );
}

#[test]
fn a_failure_mid_rename_or_delete_changes_nothing() {
    let env = Env::new();
    let core = env.open();
    core.add_text_item("a", "Bills", "Work", false, "1")
        .unwrap();
    core.add_text_item("b", "Bills", "Personal", false, "2")
        .unwrap();
    core.add_text_item("c", "Trips", "Work", false, "3")
        .unwrap();
    let before = (
        env_names(&core),
        cat_names(&core),
        core.list_items().unwrap().len(),
    );
    let snapshot = |core: &crate::Core| {
        let mut items: Vec<_> = core
            .list_items()
            .unwrap()
            .into_iter()
            .map(|i| (i.id, i.category_id, i.environment_id))
            .collect();
        items.sort();
        (env_names(core), cat_names(core), items)
    };
    let full = snapshot(&core);

    let ids = [
        cat_id(&core, "Work", "Bills"),
        cat_id(&core, "Personal", "Bills"),
    ];
    failpoint::arm(failpoint::TAXONOMY_MID);
    assert!(core.rename_categories(&ids, "Paid").is_err());
    failpoint::arm(failpoint::TAXONOMY_MID);
    assert!(core.delete_categories(&ids).is_err());
    failpoint::arm(failpoint::TAXONOMY_MID);
    assert!(core
        .delete_environment(&env_id(&core, "Work"), "Personal")
        .is_err());
    failpoint::arm(failpoint::TAXONOMY_MID);
    assert!(core
        .rename_environment(&env_id(&core, "Work"), "Job")
        .is_err());
    failpoint::disarm();

    assert_eq!(snapshot(&core), full);
    assert_eq!(
        (
            env_names(&core),
            cat_names(&core),
            core.list_items().unwrap().len()
        ),
        before
    );
}

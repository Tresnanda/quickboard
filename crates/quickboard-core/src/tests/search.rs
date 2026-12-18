//! The Summon panel's search: scope, query, last-used order, and clips
//! filling the rows Items leave.

use super::{png, Env};
use crate::fakes::{FakeAuth, FakePasteboard};
use crate::kv::SettingsPatch;
use crate::search::{scope_categories, summon, SummonQuery, SUMMON_MAX};
use crate::Core;

/// Items in creation order with pinned, distinct creation times (ms), and
/// a few clips (newest last here, so newest first in `list_clips`).
fn board(env: &Env) -> Core {
    let core = env.open();
    let items = [
        ("Wi-Fi · Cabin", "Travel", "Personal"),
        ("Flight check-in", "Travel", "Personal"),
        ("Deploy command", "Engineering", "Work"),
        ("Passport number", "Documents", "Personal"),
        ("SQL: weekly actives", "Engineering", "Work"),
        ("Lisbon itinerary", "Travel", "Personal"),
    ];
    let mut ids = Vec::new();
    for (label, cat, env_name) in items {
        ids.push(
            core.add_text_item(label, cat, env_name, false, label)
                .unwrap(),
        );
    }
    let src = env.source_file("chart.png", &png(7, 8, 8));
    ids.push(
        core.add_file_item("Q3 signups chart", "Clients", "Work", false, &src)
            .unwrap(),
    );
    core.update_settings(SettingsPatch {
        clipboard_history: Some(true),
        ..Default::default()
    })
    .unwrap();
    let pb = FakePasteboard::new();
    core.poll_clipboard(&pb, None).unwrap();
    for text in ["ssh deploy@staging.example.com", "#7a68c0", "npm run test"] {
        pb.copy_text(text, &[]);
        core.poll_clipboard(&pb, Some("Terminal")).unwrap();
    }
    pb.copy_image(&png(1, 4, 4));
    core.poll_clipboard(&pb, None).unwrap();
    drop(core);
    let db = env.db();
    for (n, id) in ids.iter().enumerate() {
        let t = 1_000 * (n as i64 + 1);
        db.execute(
            "UPDATE items SET created_at=?1, updated_at=?1, last_used_at=0 WHERE id=?2",
            rusqlite::params![t, id],
        )
        .unwrap();
    }
    env.open()
}

fn labels(r: &crate::search::SummonResults) -> Vec<String> {
    r.items.iter().map(|i| i.label.clone()).collect()
}

fn clip_values(r: &crate::search::SummonResults) -> Vec<String> {
    r.clips
        .iter()
        .map(|c| c.value.clone().unwrap_or_default())
        .collect()
}

#[test]
fn no_query_lists_the_scope_most_recent_first_and_a_use_moves_an_item_up() {
    let env = Env::new();
    let core = board(&env);
    let (items, clips) = (core.list_items().unwrap(), core.list_clips().unwrap());
    let r = summon(&items, &clips, &SummonQuery::default());
    assert_eq!(
        labels(&r),
        [
            "Q3 signups chart",
            "Lisbon itinerary",
            "SQL: weekly actives",
            "Passport number",
            "Deploy command",
            "Flight check-in",
            "Wi-Fi · Cabin",
        ]
    );
    // Seven Items leave one row: the newest text clip fills it; image clips never show.
    assert_eq!(clip_values(&r), ["npm run test"]);
    assert_eq!(r.len(), SUMMON_MAX);

    // Pasting an Item records a use: it leads next time.
    let deploy = items.iter().find(|i| i.label == "Deploy command").unwrap();
    core.copy_item(&deploy.id, &FakeAuth::allow(), &FakePasteboard::new())
        .unwrap();
    let items = core.list_items().unwrap();
    let r = summon(&items, &clips, &SummonQuery::default());
    assert_eq!(labels(&r)[0], "Deploy command");
}

#[test]
fn a_query_matches_label_category_or_environment_in_list_order_then_clips() {
    let env = Env::new();
    let core = board(&env);
    let (items, clips) = (core.list_items().unwrap(), core.list_clips().unwrap());
    let q = |text| SummonQuery {
        text,
        ..Default::default()
    };

    // "tr" is in the Travel Category: list (creation) order, not recency.
    let r = summon(&items, &clips, &q("  TR "));
    assert_eq!(
        labels(&r),
        ["Wi-Fi · Cabin", "Flight check-in", "Lisbon itinerary"]
    );
    assert!(r.clips.is_empty());

    // At most five Items; clips (label, text, source app) fill the rest.
    let r = summon(&items, &clips, &q("o"));
    assert_eq!(r.items.len(), 5);
    let r = summon(&items, &clips, &q("deploy"));
    assert_eq!(labels(&r), ["Deploy command"]);
    assert_eq!(clip_values(&r), ["ssh deploy@staging.example.com"]);
    let r = summon(&items, &clips, &q("terminal"));
    assert!(r.items.is_empty());
    assert_eq!(r.clips.len(), 3, "source app matches");

    assert!(summon(&items, &clips, &q("qwertyuiop")).is_empty());
}

#[test]
fn scope_narrows_to_an_environment_then_a_category() {
    let env = Env::new();
    let core = board(&env);
    let (items, clips) = (core.list_items().unwrap(), core.list_clips().unwrap());
    let work = core
        .list_environments()
        .unwrap()
        .into_iter()
        .find(|e| e.name == "Work")
        .unwrap()
        .id;

    assert_eq!(
        scope_categories(&items, Some(&work)),
        ["Clients", "Engineering"]
    );
    assert_eq!(
        scope_categories(&items, None),
        ["Clients", "Documents", "Engineering", "Travel"]
    );

    let in_work = SummonQuery {
        environment_id: Some(&work),
        ..Default::default()
    };
    assert_eq!(
        labels(&summon(&items, &clips, &in_work)),
        ["Q3 signups chart", "SQL: weekly actives", "Deploy command"]
    );
    let engineering = SummonQuery {
        category: Some("Engineering"),
        ..in_work
    };
    assert_eq!(
        labels(&summon(&items, &clips, &engineering)),
        ["SQL: weekly actives", "Deploy command"]
    );
    let query_in_scope = SummonQuery {
        text: "SQL",
        ..engineering
    };
    assert_eq!(
        labels(&summon(&items, &clips, &query_in_scope)),
        ["SQL: weekly actives"]
    );
}

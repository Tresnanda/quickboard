//! A made-up dataset the size and shape of a real board, for layout sweeps (`QUICKBOARD_DEMO=real`
//! with a debug `--demo`; tests call [`seed`] directly). It matches the first Mac QA's library
//! (51 Items in 7 folders, 34 Tray entries in 4 lanes, 100 clips) and adds the cases that break
//! layouts: long names, unicode and emoji, many Items in one folder, long Environment and
//! Category names, image-heavy Tray lanes, and the recovery-key nudge still waiting. All of it is
//! fake.

use std::sync::Mutex;
use std::time::Duration;

use quickboard_core::appearance::{AppearancePatch, OwnerKind};
use quickboard_core::platform::{Capture, ChangeCount, Pasteboard, PasteboardError};
use quickboard_core::{Core, FlagsPatch, ProfilePatch, SettingsPatch};

/// Whether `QUICKBOARD_DEMO=real` asks for this dataset (debug or `perf-demo` builds).
pub fn wanted() -> bool {
    crate::demo::ALLOWED && std::env::var("QUICKBOARD_DEMO").as_deref() == Ok("real")
}

/// Environments: a short one, a long one, and one in Japanese.
pub const ENVIRONMENTS: [&str; 3] = [
    "Personal",
    "Northwind Traders — Client Engagement 2026/27",
    "日本語プロジェクト 🇯🇵",
];

/// The seven folders, with the Environment each lives in.
pub const FOLDERS: [(&str, usize); 7] = [
    ("Engineering runbooks & on-call handbooks", 1),
    ("Recipes 🍋", 0),
    ("Travel", 0),
    ("Design references, moodboards and inspiration", 1),
    ("Finances / Taxes 2026", 0),
    ("Snippets", 1),
    ("東京オフィス", 2),
];

const IMAGES: [(&str, &[u8]); 4] = [
    (
        "forest-trail.png",
        include_bytes!("../assets/demo/forest-trail.png"),
    ),
    (
        "moodboard-sunset.png",
        include_bytes!("../assets/demo/moodboard-sunset.png"),
    ),
    (
        "q3-signups-chart.png",
        include_bytes!("../assets/demo/q3-signups-chart.png"),
    ),
    (
        "pasted-image-1.png",
        include_bytes!("../assets/demo/pasted-image-1.png"),
    ),
];

/// Item labels per folder (index into [`FOLDERS`]); `!` marks an image file, `*` a pinned
/// Item, `#` a Confidential one. 51 in all, 15 of them in the first folder.
const ITEMS: [(usize, &str, &str); 51] = [
    (
        0,
        "Restart the ingest workers without dropping the queue (prod, EU-West)",
        "kubectl rollout restart deploy/ingest -n prod-euw",
    ),
    (
        0,
        "*Pager escalation policy",
        "Primary 15 min, then secondary, then the EM on call.",
    ),
    (
        0,
        "Rotate the TLS certificates before they expire on the 14th",
        "certbot renew --deploy-hook ./reload.sh",
    ),
    (
        0,
        "psql read replica",
        "psql postgres://readonly@replica.internal:5432/app",
    ),
    (
        0,
        "Feature flag kill switch",
        "curl -X POST https://flags.example.com/kill/new-checkout",
    ),
    (
        0,
        "Grafana — p99 latency dashboard for the checkout service",
        "https://grafana.example.com/d/checkout-p99",
    ),
    (
        0,
        "Incident template",
        "Summary · Impact · Timeline · Root cause · Follow-ups",
    ),
    (0, "Reindex search", "./manage.py search_index --rebuild -f"),
    (0, "!Architecture diagram (v4, after the queue split)", ""),
    (
        0,
        "S3 lifecycle rule",
        "Transition to Glacier after 90 days, expire after 400.",
    ),
    (0, "Docker cleanup", "docker system prune -af --volumes"),
    (0, "Status page", "https://status.example.com"),
    (
        0,
        "Backfill script — run in batches of 5k, sleep 200 ms between",
        "for b in $(seq 0 40); do ./backfill --batch $b; sleep 0.2; done",
    ),
    (0, "VPN config", "wg-quick up northwind"),
    (
        0,
        "Datadog monitors",
        "https://app.datadoghq.com/monitors/manage",
    ),
    (
        1,
        "*Lemon pasta 🍋",
        "Zest two lemons into warm butter, add pasta water.",
    ),
    (
        1,
        "Grandma's crème brûlée",
        "6 yolks, 600 ml cream, 75 g sugar, vanilla.",
    ),
    (
        1,
        "Shakshuka for four",
        "Onion, peppers, cumin, paprika, tomatoes, 6 eggs.",
    ),
    (1, "!Sourdough crumb shot", ""),
    (1, "Overnight oats", "Oats, milk, chia, maple, berries."),
    (
        1,
        "Pad kra pao (ผัดกะเพรา)",
        "Holy basil, garlic, chilli, fish sauce, fried egg.",
    ),
    (2, "*Wi-Fi · Cabin by the lake", "pinecone-lake-42"),
    (
        2,
        "Flight check-in — TAP TP 1351 Lisbon → Porto",
        "https://example.com/check-in/QB2719",
    ),
    (2, "!Forest trail", ""),
    (2, "#Passport number", "X1234567"),
    (
        2,
        "Hotel confirmation · Rua das Flores",
        "Booking 88213, check-in after 15:00",
    ),
    (
        2,
        "Packing list ✈️",
        "Adapter, charger, passport, sunscreen.",
    ),
    (
        2,
        "Train times Porto ⇄ Lisboa",
        "Alfa Pendular 07:09, 09:09, 11:09",
    ),
    (3, "!Moodboard · sunset", ""),
    (3, "Brand palette", "#7a68c0 #f7f7f6 #0b0b0c"),
    (
        3,
        "Typeface pairing — Plus Jakarta Sans for UI, Newsreader for long-form",
        "https://fonts.example.com/pairing",
    ),
    (3, "!Q3 signups chart", ""),
    (
        3,
        "Icon grid spec",
        "24 pt grid, 2 pt stroke, 1.5 pt corner radius.",
    ),
    (3, "Figma file", "https://figma.com/file/abc123/Quickboard"),
    (
        3,
        "Motion principles",
        "Fast in, gentle out. Nothing over 400 ms.",
    ),
    (
        4,
        "#Bank account (joint)",
        "PT50 0002 0123 1234 5678 9015 4",
    ),
    (
        4,
        "Tax deadline",
        "Submit IRS form by 15 April; NIF 123456789.",
    ),
    (
        4,
        "Accountant's email",
        "maria.silva@contabilidade.example.pt",
    ),
    (
        4,
        "Receipts folder",
        "https://drive.example.com/receipts-2026",
    ),
    (
        4,
        "Subscription audit — cancel anything not used since September",
        "Spotify, iCloud, Notion, Figma, 1Password",
    ),
    (5, "*Deploy command", "./scripts/release.sh --publish"),
    (
        5,
        "SQL: weekly actives",
        "SELECT count(*) FROM events WHERE week = 51;",
    ),
    (
        5,
        "Email signature",
        "— Alex · Northwind Traders · +351 912 345 678",
    ),
    (5, "Regex: ISO date", "\\d{4}-\\d{2}-\\d{2}"),
    (
        5,
        "git: undo last commit, keep changes",
        "git reset --soft HEAD~1",
    ),
    (
        5,
        "Thanks for the quick turnaround!",
        "Thanks for the quick turnaround! Let's sync Thursday.",
    ),
    (
        6,
        "オフィスの住所",
        "東京都渋谷区神南1-2-3 ノースウィンドビル 5F",
    ),
    (6, "会議室の予約", "https://example.jp/rooms"),
    (6, "Wi-Fi パスワード", "sakura-2026-guest"),
    (6, "!ホワイトボードの写真", ""),
    (
        6,
        "Shinkansen tickets 新幹線",
        "Tokyo → Kyoto, Nozomi 225, car 7, seats 12A–12B",
    ),
];

/// Tray lanes besides the Shelf.
pub const LANES: [&str; 3] = [
    "Launch checklist — Q1 2027 marketing site",
    "📸 Screenshots",
    "Lisboa ⇄ Porto",
];

/// Fill an empty core with the dataset.
pub fn seed(core: &Core) -> Result<(), String> {
    // Named like a demo folder, so a launch sweeps it if seeding is ever cut short.
    let files = tempfile::Builder::new()
        .prefix(&format!("{}files-", crate::launch::DEMO_PREFIX))
        .tempdir()
        .map_err(|e| format!("real demo files: {e}"))?;
    for name in ENVIRONMENTS {
        core.create_environment(name)?;
    }
    let envs = core.list_environments()?;
    let env_id = |name: &str| envs.iter().find(|e| e.name == name).map(|e| e.id.clone());
    if let Some(id) = env_id(ENVIRONMENTS[1]) {
        let patch = AppearancePatch {
            icon: Some(Some("code".to_owned())),
            ..AppearancePatch::default()
        };
        core.set_appearance(OwnerKind::Environment, &id, &patch)?;
    }
    let mut image = 0;
    for (folder, label, value) in ITEMS {
        let (category, env) = FOLDERS[folder];
        let env = ENVIRONMENTS[env];
        let pinned = label.starts_with('*');
        let confidential = label.starts_with('#');
        let is_image = label.starts_with('!');
        let label = label.trim_start_matches(['*', '#', '!']);
        let id = if is_image {
            let (name, bytes) = IMAGES[image % IMAGES.len()];
            image += 1;
            let path = files.path().join(format!("{image}-{name}"));
            std::fs::write(&path, bytes).map_err(|e| format!("{name}: {e}"))?;
            core.add_file_item(label, category, env, false, &path.to_string_lossy())?
        } else {
            core.add_text_item(label, category, env, confidential, value)?
        };
        if pinned {
            core.set_pinned(&id, true)?;
        }
        std::thread::sleep(Duration::from_millis(2));
    }
    seed_clips(core)?;
    seed_tray(core, files.path())?;
    core.update_profile(ProfilePatch {
        name: Some("Alexandra Konstantinopoulou-Whitfield".into()),
        status: Some(Some("Working from the Lisbon office until March".into())),
        ..ProfilePatch::default()
    })?;
    // Onboarded, but the recovery key isn't saved yet: its nudge shows, as on a real Mac.
    core.update_flags(FlagsPatch {
        onboarded: Some(true),
        ..Default::default()
    })?;
    Ok(())
}

/// 100 clips, every seventh an image, from a handful of apps.
fn seed_clips(core: &Core) -> Result<(), String> {
    core.update_settings(SettingsPatch {
        clipboard_history: Some(true),
        ..SettingsPatch::default()
    })?;
    let pb = Scripted::default();
    core.poll_clipboard(&pb, None)?;
    let apps = [
        "Terminal", "Safari", "Figma", "Slack", "Notes", "Xcode", "メモ",
    ];
    let texts = [
        "ssh deploy@staging.example.com",
        "https://docs.example.com/onboarding/very/long/path/that/keeps/going?ref=quickboard",
        "Meeting moved to Thursday 3pm — same room",
        "#7a68c0",
        "npm run test -- --watch",
        "Remember: invoices go out on the 1st. 🧾",
        "東京都渋谷区神南1-2-3",
        "SELECT * FROM orders WHERE created_at > now() - interval '7 days' ORDER BY total DESC;",
    ];
    for i in 0..100 {
        if i % 7 == 3 {
            pb.copy(Capture::ImagePng(IMAGES[i % IMAGES.len()].1.to_vec()));
        } else {
            pb.copy(Capture::Text(format!("{} ({i})", texts[i % texts.len()])));
        }
        core.poll_clipboard(&pb, Some(apps[i % apps.len()]))?;
    }
    Ok(())
}

/// 34 entries in 4 lanes: text, links, board Items and many images.
fn seed_tray(core: &Core, dir: &std::path::Path) -> Result<(), String> {
    for lane in LANES {
        core.tray_add_lane(lane)?;
    }
    let image = |n: usize, lane: Option<&str>, label: &str| -> Result<(), String> {
        let (name, bytes) = IMAGES[n % IMAGES.len()];
        let path = dir.join(format!("tray-{n}-{name}"));
        std::fs::write(&path, bytes).map_err(|e| format!("{name}: {e}"))?;
        core.tray_add_path(&path, label, lane)?;
        Ok(())
    };
    // Shelf: 10.
    let items = core.list_items()?;
    for item in items.iter().filter(|i| !i.confidential).take(3) {
        core.tray_add_item(&item.id, &item.label)?;
    }
    for (label, value) in [
        (
            "Draft reply to Northwind about the revised statement of work",
            "Sounds good, let's do Thursday.",
        ),
        ("Invoice link", "https://billing.example.com/inv/2026-12"),
        ("会議メモ", "来週の火曜日に再確認"),
    ] {
        let url = quickboard_core::clipboard::is_url(value);
        core.tray_add_text(label, value, url, None, false)?;
    }
    for n in 0..4 {
        image(
            n,
            None,
            &format!("Screenshot 2026-12-1{n} at 09.4{n}.12.png"),
        )?;
    }
    // Launch checklist: 8, mostly text.
    for (i, label) in [
        "Hero copy — final, approved by legal on Tuesday",
        "Pricing table numbers",
        "OG image",
        "Press kit link",
        "Changelog for v1.0 — everything since the beta, grouped by area",
        "Launch tweet 🚀",
        "Support macros",
        "Status page banner text",
    ]
    .iter()
    .enumerate()
    {
        if i == 2 {
            image(i, Some(LANES[0]), label)?;
        } else {
            core.tray_add_text(label, label, false, Some(LANES[0]), false)?;
        }
    }
    // Screenshots: 12 images.
    for n in 0..12 {
        image(
            n + 4,
            Some(LANES[1]),
            &format!(
                "CleanShot 2026-12-{:02} at 14.{:02}.33@2x.png",
                4 + n,
                10 + n
            ),
        )?;
    }
    // Trip: 4.
    for (label, value) in [
        ("Airbnb check-in code", "4417#"),
        (
            "Restaurant: Cantinho do Avillez",
            "https://example.pt/avillez",
        ),
    ] {
        let url = quickboard_core::clipboard::is_url(value);
        core.tray_add_text(label, value, url, Some(LANES[2]), false)?;
    }
    image(16, Some(LANES[2]), "Ponte Dom Luís I at sunset 🌅")?;
    image(17, Some(LANES[2]), "Tram 28")?;
    Ok(())
}

#[derive(Default)]
struct Scripted {
    state: Mutex<(ChangeCount, Option<Capture>)>,
}

impl Scripted {
    fn copy(&self, c: Capture) {
        let mut s = self.state.lock().unwrap_or_else(|e| e.into_inner());
        s.0 += 1;
        s.1 = Some(c);
    }
}

impl Pasteboard for Scripted {
    fn write_text(&self, _text: &str) -> Result<ChangeCount, PasteboardError> {
        Err(PasteboardError("read-only".into()))
    }
    fn write_image(&self, _bytes: &[u8]) -> Result<ChangeCount, PasteboardError> {
        Err(PasteboardError("read-only".into()))
    }
    fn change_count(&self) -> ChangeCount {
        self.state.lock().unwrap_or_else(|e| e.into_inner()).0
    }
    fn offered_types(&self) -> Vec<String> {
        Vec::new()
    }
    fn read(&self) -> Option<Capture> {
        self.state
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .1
            .clone()
    }
}

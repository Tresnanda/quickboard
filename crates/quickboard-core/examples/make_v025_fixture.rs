//! Generate the v0.2.5-format fixture data folder used by the migration tests.
//!
//! Run from the repo root:
//!
//! ```sh
//! cargo run -p quickboard-core --example make_v025_fixture -- crates/quickboard-core/tests/fixtures/v025
//! ```
//!
//! The committed fixture was made by this example at the commit that added it
//! (604efed), when it called the unchanged v0.2.5 `store::Store`. Format v2
//! made that store private and v1 write-free, so the example now carries the
//! v0.2.5 writes itself ([`V025Store`], a line-for-line copy of what
//! `Store::open`, `add_text`, `add_file`, `set_pinned` and `save_clips` did:
//! no AAD, no header, seconds, plaintext labels). It writes `data/` (the
//! app-data folder: `quickboard.db`, `blobs/<id>.bin`, `clips.enc`) and
//! `manifest.json`, the expected plaintext the migration tests check against.
//! File bytes are a deterministic pattern, see [`pattern`].

use std::path::{Path, PathBuf};

use aes_gcm::aead::{Aead, KeyInit};
use aes_gcm::{Aes256Gcm, Key, Nonce};
use rand::RngCore;

/// v1 encryption: `nonce (12) || ciphertext+tag`, no AAD.
fn v1_encrypt(key: &[u8; 32], plaintext: &[u8]) -> Vec<u8> {
    let cipher = Aes256Gcm::new(Key::<Aes256Gcm>::from_slice(key));
    let mut nonce = [0u8; 12];
    rand::thread_rng().fill_bytes(&mut nonce);
    let mut out = nonce.to_vec();
    out.extend(
        cipher
            .encrypt(Nonce::from_slice(&nonce), plaintext)
            .unwrap(),
    );
    out
}

/// The v0.2.5 store's write paths.
struct V025Store {
    conn: rusqlite::Connection,
    key: [u8; 32],
    data_dir: PathBuf,
}

impl V025Store {
    fn open(db: &Path, key: [u8; 32]) -> Self {
        let conn = rusqlite::Connection::open(db).unwrap();
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS items(
               id TEXT PRIMARY KEY, label TEXT, kind TEXT, category TEXT,
               confidential INTEGER, pinned INTEGER, body BLOB,
               created_at INTEGER, updated_at INTEGER, last_used_at INTEGER, use_count INTEGER,
               environment TEXT NOT NULL DEFAULT 'Personal');",
        )
        .unwrap();
        V025Store {
            conn,
            key,
            data_dir: db.parent().unwrap().to_path_buf(),
        }
    }

    fn insert(
        &self,
        kind: &str,
        label: &str,
        cat: &str,
        env: &str,
        conf: bool,
        body: Vec<u8>,
    ) -> String {
        let id = uuid::Uuid::new_v4().to_string();
        self.conn
            .execute(
                "INSERT INTO items (id,label,kind,category,confidential,pinned,body,created_at,updated_at,last_used_at,use_count,environment) \
                 VALUES(?1,?2,?3,?4,?5,0,?6,0,0,0,0,?7)",
                rusqlite::params![id, label, kind, cat, conf as i64, body, env],
            )
            .unwrap();
        id
    }

    fn add_text(&self, label: &str, cat: &str, env: &str, conf: bool, value: &str) -> String {
        self.insert(
            "Text",
            label,
            cat,
            env,
            conf,
            v1_encrypt(&self.key, value.as_bytes()),
        )
    }

    #[allow(clippy::too_many_arguments)]
    fn add_file(
        &self,
        label: &str,
        cat: &str,
        env: &str,
        conf: bool,
        filename: &str,
        mime: &str,
        bytes: &[u8],
    ) -> String {
        let meta = serde_json::json!({ "filename": filename, "mime": mime, "size": bytes.len() });
        let id = self.insert(
            "File",
            label,
            cat,
            env,
            conf,
            v1_encrypt(&self.key, meta.to_string().as_bytes()),
        );
        let blobs = self.data_dir.join("blobs");
        std::fs::create_dir_all(&blobs).unwrap();
        std::fs::write(
            blobs.join(format!("{id}.bin")),
            v1_encrypt(&self.key, bytes),
        )
        .unwrap();
        id
    }

    fn set_pinned(&self, id: &str, pinned: bool) {
        self.conn
            .execute(
                "UPDATE items SET pinned=?1 WHERE id=?2",
                rusqlite::params![pinned as i64, id],
            )
            .unwrap();
    }

    fn save_clips(&self, json: &str) {
        std::fs::write(
            self.data_dir.join("clips.enc"),
            v1_encrypt(&self.key, json.as_bytes()),
        )
        .unwrap();
    }
}

/// The known test DEK every fixture ciphertext is encrypted under.
const FIXTURE_KEY: [u8; 32] = *b"quickboard-v0.2.5-fixture-key-32";

/// File bytes: a cheap deterministic pattern, so the manifest only stores a
/// seed and a length. The migration tests carry the same function.
fn pattern(seed: u32, len: usize) -> Vec<u8> {
    (0..len as u32)
        .map(|i| (i.wrapping_add(seed).wrapping_mul(2_654_435_761) >> 24) as u8)
        .collect()
}

enum Body {
    Text(&'static str),
    File {
        filename: &'static str,
        mime: &'static str,
        seed: u32,
        size: usize,
    },
}

struct Spec {
    label: &'static str,
    category: &'static str,
    environment: &'static str,
    confidential: bool,
    pinned: bool,
    use_count: i64,
    body: Body,
}

fn specs() -> Vec<Spec> {
    use Body::*;
    vec![
        Spec {
            label: "Wi-Fi password",
            category: "Home",
            environment: "Personal",
            confidential: false,
            pinned: true,
            use_count: 4,
            body: Text("correct horse battery staple"),
        },
        Spec {
            label: "KTP number",
            category: "Identity",
            environment: "Personal",
            confidential: true,
            pinned: false,
            use_count: 1,
            body: Text("3171234567890001"),
        },
        Spec {
            label: "Standup link",
            category: "Meetings",
            environment: "Work",
            confidential: false,
            pinned: true,
            use_count: 12,
            body: Text("https://meet.example.com/abc-defg-hij"),
        },
        Spec {
            label: "SQL snippet — Zoë's report ✓",
            category: "Snippets",
            environment: "Work",
            confidential: false,
            pinned: false,
            use_count: 0,
            body: Text("SELECT *\n  FROM reports\n WHERE owner = 'Zoë' -- ✓\n"),
        },
        Spec {
            label: "Stripe test key",
            category: "Secrets",
            environment: "Side project",
            confidential: true,
            pinned: true,
            use_count: 2,
            body: Text("sk_test_51Hq0000000000000000000000"),
        },
        Spec {
            label: "Empty note",
            category: "Uncategorized",
            environment: "Personal",
            confidential: false,
            pinned: false,
            use_count: 0,
            body: Text(""),
        },
        Spec {
            label: "Logo",
            category: "Brand",
            environment: "Work",
            confidential: false,
            pinned: true,
            use_count: 3,
            body: File {
                filename: "logo.png",
                mime: "image/png",
                seed: 1,
                size: 2_048,
            },
        },
        Spec {
            label: "Passport scan",
            category: "Identity",
            environment: "Personal",
            confidential: true,
            pinned: false,
            use_count: 0,
            body: File {
                filename: "passport.jpg",
                mime: "image/jpeg",
                seed: 2,
                size: 5_000,
            },
        },
        Spec {
            label: "Dataset",
            category: "Archive",
            environment: "Side project",
            confidential: false,
            pinned: false,
            use_count: 0,
            // > 1 MiB and not a multiple of 64 KiB.
            body: File {
                filename: "dataset.bin",
                mime: "application/octet-stream",
                seed: 3,
                size: 1_572_864 + 7,
            },
        },
        Spec {
            label: "Contract",
            category: "Docs",
            environment: "Work",
            confidential: false,
            pinned: false,
            use_count: 1,
            body: File {
                filename: "contract.pdf",
                mime: "application/pdf",
                seed: 4,
                size: 777,
            },
        },
    ]
}

/// The Clipboard history buffer as the v0.2.5 frontend saved it.
const CLIPS_JSON: &str = r#"[{"id":"c3","kind":"image","thumb":"data:image/png;base64,iVBORw0KGgo=","path":"/var/folders/xx/T/quickboard-clip/18f0/clip.png","mime":"image/png","label":"Image 1","ts":1765000300},{"id":"c2","kind":"text","value":"https://example.com/docs","label":"https://example.com/docs","isUrl":true,"sourceApp":"Safari","ts":1765000200},{"id":"c1","kind":"text","value":"hello from the clipboard","label":"hello from the clipboard","ts":1765000100}]"#;

fn main() {
    let out: PathBuf = std::env::args_os()
        .nth(1)
        .expect("usage: make_v025_fixture <out dir>")
        .into();
    let data = out.join("data");
    if data.exists() {
        std::fs::remove_dir_all(&data).unwrap();
    }
    std::fs::create_dir_all(&data).unwrap();
    let db = data.join("quickboard.db");

    let store = V025Store::open(&db, FIXTURE_KEY);
    let mut manifest_items = Vec::new();
    let mut ids = Vec::new();
    for s in specs() {
        let id = match &s.body {
            Body::Text(v) => store.add_text(s.label, s.category, s.environment, s.confidential, v),
            Body::File {
                filename,
                mime,
                seed,
                size,
            } => store.add_file(
                s.label,
                s.category,
                s.environment,
                s.confidential,
                filename,
                mime,
                &pattern(*seed, *size),
            ),
        };
        if s.pinned {
            store.set_pinned(&id, true);
        }
        ids.push(id);
    }
    store.save_clips(CLIPS_JSON);
    drop(store);

    // Pin the timestamps (seconds, as v0.2.5 stored them) so the fixture is
    // stable and the tests can check the seconds-to-milliseconds conversion.
    let conn = rusqlite::Connection::open(&db).unwrap();
    for (i, (id, s)) in ids.iter().zip(specs()).enumerate() {
        let created = 1_765_000_000 + i as i64 * 3_600;
        let updated = created + 60;
        let used = if s.use_count > 0 {
            created + 7_200
        } else {
            created
        };
        conn.execute(
            "UPDATE items SET created_at=?1, updated_at=?2, last_used_at=?3, use_count=?4 WHERE id=?5",
            rusqlite::params![created, updated, used, s.use_count, id],
        )
        .unwrap();
        let mut entry = serde_json::json!({
            "id": id,
            "label": s.label,
            "category": s.category,
            "environment": s.environment,
            "confidential": s.confidential,
            "pinned": s.pinned,
            "created_at": created,
            "updated_at": updated,
            "last_used_at": used,
            "use_count": s.use_count,
        });
        match s.body {
            Body::Text(v) => {
                entry["kind"] = "Text".into();
                entry["value"] = v.into();
            }
            Body::File {
                filename,
                mime,
                seed,
                size,
            } => {
                entry["kind"] = "File".into();
                entry["filename"] = filename.into();
                entry["mime"] = mime.into();
                entry["seed"] = seed.into();
                entry["size"] = size.into();
            }
        }
        manifest_items.push(entry);
    }
    drop(conn);

    let manifest = serde_json::json!({
        "format": "v0.2.5",
        "key": String::from_utf8(FIXTURE_KEY.to_vec()).unwrap(),
        "items": manifest_items,
        "clips_json": CLIPS_JSON,
    });
    std::fs::write(
        out.join("manifest.json"),
        serde_json::to_string_pretty(&manifest).unwrap() + "\n",
    )
    .unwrap();
    println!("wrote {} items to {}", ids.len(), data.display());
}

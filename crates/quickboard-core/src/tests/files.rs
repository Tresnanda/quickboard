//! Chunked file blobs (format v2) and P0-6: delete removes the file, orphans
//! are swept.

use std::io::Read;

use super::{names, pattern, Env};
use crate::fakes::FakeAuth;

/// 64 KiB, the segment size.
const SEG: usize = 64 * 1024;
/// On-disk sizes: header, and per-record overhead (nonce + tag).
const HEADER: u64 = 24;
const RECORD_OVERHEAD: u64 = 28;

fn read_all(core: &crate::Core, id: &str) -> std::io::Result<Vec<u8>> {
    let (_, mut r) = core.open_file(id, &FakeAuth::allow()).unwrap();
    let mut out = Vec::new();
    r.read_to_end(&mut out)?;
    Ok(out)
}

#[test]
fn files_of_every_size_round_trip_as_a_stream() {
    let env = Env::new();
    let core = env.open();
    for (i, len) in [0, 1, SEG - 1, SEG, SEG + 1, 3 * SEG, 3 * SEG + 17]
        .into_iter()
        .enumerate()
    {
        let bytes = pattern(i as u32, len);
        let src = env.source_file(&format!("f{i}.bin"), &bytes);
        let id = core
            .add_file_item("f", "Files", "Personal", false, &src)
            .unwrap();
        let (info, mut reader) = core.open_file(&id, &FakeAuth::allow()).unwrap();
        assert_eq!(info.filename, format!("f{i}.bin"));
        assert_eq!(info.mime, "application/octet-stream");
        assert_eq!(info.size, len as u64);
        // Read in small, odd steps to exercise segment boundaries.
        let mut got = Vec::new();
        let mut buf = [0u8; 1000];
        loop {
            let n = reader.read(&mut buf).unwrap();
            if n == 0 {
                break;
            }
            got.extend_from_slice(&buf[..n]);
        }
        assert_eq!(got.len(), len, "size {len}");
        assert!(got == bytes, "bytes differ for size {len}");
    }
}

#[test]
fn blobs_are_chunked_and_encrypted_on_disk() {
    let env = Env::new();
    let core = env.open();
    let marker = b"PLAINTEXT-MARKER-".repeat(10_000); // 170 KB: 3 segments
    let src = env.source_file("m.txt", &marker);
    core.add_file_item("m", "Files", "Personal", false, &src)
        .unwrap();
    let blob = names(&env.blobs()).pop().unwrap();
    assert!(blob.ends_with(".qb2"));
    let on_disk = std::fs::read(env.blobs().join(blob)).unwrap();
    assert!(!String::from_utf8_lossy(&on_disk).contains("PLAINTEXT-MARKER"));
    assert_eq!(&on_disk[..4], b"QBB\x02");
    let segments = marker.len().div_ceil(SEG) as u64;
    assert_eq!(
        on_disk.len() as u64,
        HEADER + marker.len() as u64 + segments * RECORD_OVERHEAD
    );
}

#[test]
fn a_truncated_or_extended_blob_fails_to_decrypt() {
    let env = Env::new();
    let core = env.open();
    let bytes = pattern(5, 3 * SEG + 100);
    let src = env.source_file("big.bin", &bytes);
    let id = core
        .add_file_item("big", "Files", "Personal", false, &src)
        .unwrap();
    let path = env.blobs().join(names(&env.blobs()).pop().unwrap());
    let original = std::fs::read(&path).unwrap();
    let full_record = SEG as u64 + RECORD_OVERHEAD;

    // Cut at a record boundary: drop the short final segment entirely.
    let at_boundary = (HEADER + 3 * full_record) as usize;
    // Cut inside the final record, and inside a middle record.
    let cuts = [
        at_boundary,
        original.len() - 5,
        (HEADER + full_record + 10) as usize,
    ];
    for cut in cuts {
        std::fs::write(&path, &original[..cut]).unwrap();
        let err = read_all(&core, &id).expect_err("truncation must be detected");
        assert_eq!(err.kind(), std::io::ErrorKind::InvalidData, "cut at {cut}");
    }

    // Trailing bytes after the final segment.
    let mut longer = original.clone();
    longer.extend_from_slice(b"junk");
    std::fs::write(&path, &longer).unwrap();
    assert!(read_all(&core, &id).is_err());

    // A swapped pair of records (same length) fails too.
    let mut swapped = original.clone();
    let r0 = HEADER as usize..(HEADER + full_record) as usize;
    let r1 = (HEADER + full_record) as usize..(HEADER + 2 * full_record) as usize;
    let first = original[r0.clone()].to_vec();
    swapped[r0.start..r0.end].copy_from_slice(&original[r1.clone()]);
    swapped[r1.start..r1.end].copy_from_slice(&first);
    std::fs::write(&path, &swapped).unwrap();
    assert!(read_all(&core, &id).is_err());

    // The intact blob still reads.
    std::fs::write(&path, &original).unwrap();
    assert!(read_all(&core, &id).unwrap() == bytes);
    // Whole-file egress paths report the failure too.
    std::fs::write(&path, &original[..at_boundary]).unwrap();
    assert!(core.file_to_temp(&id, &FakeAuth::allow()).is_err());
    assert!(core.image_data_url(&id, &FakeAuth::allow()).is_err());
}

#[test]
fn delete_removes_the_blob_and_the_rows_ciphertext() {
    let env = Env::new();
    let core = env.open();
    let src = env.source_file("passport.jpg", &pattern(1, 10_000));
    let file = core
        .add_file_item("Passport", "Identity", "Personal", true, &src)
        .unwrap();
    let text = core
        .add_text_item("PIN", "Bank", "Personal", true, "1234")
        .unwrap();
    assert_eq!(names(&env.blobs()).len(), 1);

    core.delete_item(&file).unwrap();
    core.delete_item(&text).unwrap();
    assert!(
        names(&env.blobs()).is_empty(),
        "the blob is gone right away"
    );
    assert!(core.list_items().unwrap().is_empty());
    assert!(core.open_file(&file, &FakeAuth::allow()).is_err());
    drop(core);

    let db = env.db();
    let mut stmt = db
        .prepare(
            "SELECT deleted_at, label, body, file_meta, blob_name, mime, size, category_id, environment_id \
             FROM items",
        )
        .unwrap();
    let rows: Vec<(Option<i64>, bool)> = stmt
        .query_map([], |r| {
            let mut all_null = true;
            for i in 1..9 {
                all_null &= r.get_ref(i)?.data_type() == rusqlite::types::Type::Null;
            }
            Ok((r.get(0)?, all_null))
        })
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap();
    assert_eq!(rows.len(), 2, "tombstones stay");
    for (deleted_at, all_null) in rows {
        assert!(deleted_at.is_some());
        assert!(all_null, "every ciphertext and name is cleared");
    }
}

#[test]
fn a_deleted_rows_ciphertext_is_gone_from_the_database_file() {
    let env = Env::new();
    let id = env
        .open()
        .add_text_item("Doomed label", "x", "Personal", true, "doomed value")
        .unwrap();
    let (label, body): (Vec<u8>, Vec<u8>) = env
        .db()
        .query_row("SELECT label, body FROM items WHERE id=?1", [&id], |r| {
            Ok((r.get(0)?, r.get(1)?))
        })
        .unwrap();
    env.open().delete_item(&id).unwrap();
    let db = std::fs::read(env.data().join("quickboard.db")).unwrap();
    let contains = |needle: &[u8]| db.windows(needle.len()).any(|w| w == needle);
    assert!(!contains(&label[20..]), "label ciphertext overwritten");
    assert!(!contains(&body[20..]), "body ciphertext overwritten");
}

#[test]
fn orphan_blobs_are_swept_on_open() {
    let env = Env::new();
    let core = env.open();
    let src = env.source_file("keep.pdf", b"%PDF keep");
    let id = core
        .add_file_item("Keep", "Docs", "Personal", false, &src)
        .unwrap();
    drop(core);
    let live = names(&env.blobs());
    std::fs::write(env.blobs().join("orphan.qb2"), b"left by a crash").unwrap();
    std::fs::write(env.blobs().join(".tmp-interrupted"), b"half").unwrap();
    std::fs::write(env.blobs().join("old-item.bin"), b"v1").unwrap();

    let core = env.open();
    assert_eq!(names(&env.blobs()), live);
    assert_eq!(read_all(&core, &id).unwrap(), b"%PDF keep");
    assert_eq!(core.sweep_orphan_blobs().unwrap(), 0);
}

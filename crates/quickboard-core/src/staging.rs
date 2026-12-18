//! Temporary plaintext files for drag-out, and the startup sweep that
//! reclaims them.
//!
//! `<temp>/quickboard-drag/<name>` is flat: drag-out decrypts, drag icons and
//! text files riding along in a mixed drag. Each lives only while its drag is
//! in flight ([`crate::Core::release_drag_files`]); the sweep catches the rest.
//! (Before format v3, Tray files were staged in `<data>/staged/` and image
//! clips in `<temp>/quickboard-clip/`, in plaintext; the 2→3 migration
//! imports both as encrypted blobs and deletes them.)

use std::collections::HashSet;
use std::path::Path;
use std::time::Duration;

/// Nanoseconds since the Unix epoch, used as a unique per-file stamp.
pub fn now_nanos() -> u128 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0)
}

/// A file name safe to create in a temp folder: path separators and NUL
/// become `_`, the name is trimmed and capped at 120 characters, an empty
/// name becomes "file", and `ext` is appended when the name has none.
pub fn safe_file_name(name: &str, ext: &str) -> String {
    let cleaned: String = name
        .chars()
        .map(|c| match c {
            '/' | '\\' | ':' | '\0' => '_',
            c => c,
        })
        .collect();
    let trimmed = cleaned.trim().trim_start_matches('.');
    let mut out: String = if trimmed.is_empty() {
        "file".to_string()
    } else {
        trimmed.chars().take(120).collect()
    };
    if !out.contains('.') && !ext.is_empty() {
        out = format!("{out}.{ext}");
    }
    out
}

/// Write a Tray text entry to `dir/<sanitized label>.txt` so it can ride along
/// in a mixed (files + text) drag-out as a real file. Empty labels become
/// `note.txt`; names are capped at 40 characters.
pub fn write_text_note(dir: &Path, label: &str, value: &str) -> Result<String, String> {
    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let safe: String = label
        .chars()
        .map(|c| {
            if c.is_alphanumeric() || c == ' ' || c == '-' || c == '_' {
                c
            } else {
                '_'
            }
        })
        .collect();
    let trimmed = safe.trim();
    let name: String = if trimmed.is_empty() {
        "note".to_string()
    } else {
        trimmed.chars().take(40).collect()
    };
    let p = dir.join(format!("{name}.txt"));
    std::fs::write(&p, value).map_err(|e| e.to_string())?;
    Ok(p.to_string_lossy().to_string())
}

/// Whether `p` was modified within `grace` (unknown/future mtime counts as old).
fn young(p: &Path, grace: Duration) -> bool {
    std::fs::metadata(p)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| t.elapsed().ok())
        .map(|age| age < grace)
        .unwrap_or(false)
}

/// Remove files directly under `root`
/// not in `keep` (and older than `grace`); subdirectories are skipped. Best-effort:
/// per-entry errors are skipped. Returns the count removed.
pub fn sweep_flat_dir(root: &Path, keep: &HashSet<String>, grace: Duration) -> u32 {
    let mut removed = 0u32;
    let entries = match std::fs::read_dir(root) {
        Ok(e) => e,
        Err(_) => return 0, // no temp dir yet — nothing to reclaim
    };
    for f in entries.flatten() {
        let p = f.path();
        if p.is_dir() {
            continue;
        }
        let path_str = p.to_string_lossy().to_string();
        if keep.contains(&path_str) || young(&p, grace) {
            continue; // referenced, or too fresh to judge — leave it
        }
        if std::fs::remove_file(&p).is_ok() {
            removed += 1;
        }
    }
    removed
}

#[cfg(test)]
mod tests {
    use super::*;

    // A private scratch dir under the OS temp dir.
    fn scratch(tag: &str) -> std::path::PathBuf {
        let d = std::env::temp_dir().join(format!("qb-cmd-test-{tag}-{}", now_nanos()));
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn safe_file_name_strips_separators_and_backfills_an_extension() {
        assert_eq!(safe_file_name("My File (1).pdf", "png"), "My File (1).pdf");
        assert_eq!(safe_file_name("../a/b", ""), "_a_b");
        assert_eq!(safe_file_name("  ", "png"), "file.png");
        assert_eq!(
            safe_file_name("Pasted image 3", "png"),
            "Pasted image 3.png"
        );
    }

    #[test]
    fn write_text_note_sanitizes_and_defaults_name() {
        let root = scratch("note");
        let p = write_text_note(&root, "a/b: c", "hello").unwrap();
        assert!(p.ends_with("a_b_ c.txt"), "got {p}");
        assert_eq!(std::fs::read_to_string(&p).unwrap(), "hello");
        let q = write_text_note(&root, " ?? ", "x").unwrap();
        assert!(q.ends_with("__.txt"), "got {q}");
        let r = write_text_note(&root, "   ", "x").unwrap();
        assert!(r.ends_with("note.txt"), "got {r}");
        std::fs::remove_dir_all(&root).ok();
    }

    // A top-level file in a flat temp dir (the quickboard-drag layout).
    fn write_flat(root: &Path, name: &str, bytes: &[u8]) -> String {
        let p = root.join(name);
        std::fs::write(&p, bytes).unwrap();
        p.to_string_lossy().to_string()
    }

    #[test]
    fn sweep_flat_removes_orphans_but_keeps_referenced() {
        let root = scratch("flat-sweep");
        let keep = write_flat(&root, "keep.png", b"1");
        let orphan = write_flat(&root, "orphan.txt", b"2");
        let set: HashSet<String> = [keep.clone()].into_iter().collect();
        // grace 0: nothing counts as "young", so the orphan is eligible immediately.
        assert_eq!(sweep_flat_dir(&root, &set, Duration::ZERO), 1);
        assert!(Path::new(&keep).exists());
        assert!(!Path::new(&orphan).exists());
        std::fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn sweep_flat_grace_spares_fresh_files() {
        let root = scratch("flat-grace");
        let fresh = write_flat(&root, "fresh.png", b"3");
        // a just-written file is too young to reclaim even when unreferenced.
        assert_eq!(
            sweep_flat_dir(&root, &HashSet::new(), Duration::from_secs(3600)),
            0
        );
        assert!(Path::new(&fresh).exists());
        std::fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn sweep_flat_skips_subdirs_and_missing_root() {
        let root = scratch("flat-skip");
        std::fs::create_dir_all(root.join("nested")).unwrap();
        let inner = write_flat(&root.join("nested"), "inner.png", b"4");
        // subdirectories (and their contents) are out of scope for the flat sweep.
        assert_eq!(sweep_flat_dir(&root, &HashSet::new(), Duration::ZERO), 0);
        assert!(Path::new(&inner).exists());
        // a root that doesn't exist yet is a no-op, not an error.
        assert_eq!(
            sweep_flat_dir(&root.join("nope"), &HashSet::new(), Duration::ZERO),
            0
        );
        std::fs::remove_dir_all(&root).ok();
    }
}

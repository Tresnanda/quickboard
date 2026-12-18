//! Staged and temporary files on disk, and the startup sweeps that reclaim them.
//!
//! Layouts:
//! - `<data>/staged/<stamp:x>/<name>`: durable Tray staging (survives reboots).
//! - `<temp>/quickboard-clip/<stamp:x>/clip.png`: Clipboard-lane image captures.
//! - `<temp>/quickboard-drag/<name>`: flat; drag-out decrypts, drag icons and
//!   text files riding along in a mixed drag.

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

/// Write `bytes` to `root/<stamp>/<clean name>` and return the path. A unique
/// per-file subdir keeps the basename clean (it drives the committed filename +
/// mime) while avoiding collisions. `ext` backfills an extension when `name` has
/// none.
pub fn write_staged(
    root: &Path,
    stamp: u128,
    name: &str,
    ext: &str,
    bytes: &[u8],
) -> Result<String, String> {
    let safe: String = name
        .chars()
        .map(|c| {
            if c.is_alphanumeric() || c == '.' || c == ' ' || c == '-' || c == '_' {
                c
            } else {
                '_'
            }
        })
        .collect();
    let trimmed = safe.trim();
    let mut fname: String = if trimmed.is_empty() {
        "image".to_string()
    } else {
        trimmed.chars().take(60).collect()
    };
    if !fname.contains('.') && !ext.is_empty() {
        fname = format!("{fname}.{ext}");
    }
    let dir = root.join(format!("{stamp:x}"));
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let p = dir.join(&fname);
    std::fs::write(&p, bytes).map_err(|e| e.to_string())?;
    Ok(p.to_string_lossy().to_string())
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

/// Return the subset of `paths` that still exist on disk, so the Tray can prune
/// entries whose staged bytes were already reaped (they're unrecoverable).
pub fn existing_paths(paths: Vec<String>) -> Vec<String> {
    paths
        .into_iter()
        .filter(|p| Path::new(p).exists())
        .collect()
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

/// Remove files under `root` not in `keep` (and older than `grace`), dropping the
/// now-empty stamp subdirs. Best-effort: per-entry errors are skipped. Returns the
/// count removed.
pub fn sweep_dir(root: &Path, keep: &HashSet<String>, grace: Duration) -> u32 {
    let mut removed = 0u32;
    let subdirs = match std::fs::read_dir(root) {
        Ok(e) => e,
        Err(_) => return 0, // no staged dir yet — nothing to reclaim
    };
    for sub in subdirs.flatten() {
        let subdir = sub.path();
        if !subdir.is_dir() {
            continue;
        }
        let mut kept_any = false;
        if let Ok(files) = std::fs::read_dir(&subdir) {
            for f in files.flatten() {
                let p = f.path();
                let path_str = p.to_string_lossy().to_string();
                if keep.contains(&path_str) || young(&p, grace) {
                    kept_any = true; // referenced, or too fresh to judge — leave it
                } else if std::fs::remove_file(&p).is_ok() {
                    removed += 1;
                } else {
                    kept_any = true;
                }
            }
        }
        if !kept_any {
            let _ = std::fs::remove_dir_all(&subdir);
        }
    }
    removed
}

/// Like `sweep_dir`, but for a flat layout: remove files directly under `root`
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
    use crate::mime::ext_for_mime;

    // A private scratch dir under the OS temp dir.
    fn scratch(tag: &str) -> std::path::PathBuf {
        let d = std::env::temp_dir().join(format!("qb-cmd-test-{tag}-{}", now_nanos()));
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn write_staged_backfills_extension_from_mime() {
        let root = scratch("ext");
        let p = write_staged(&root, 0x1a, "logo", ext_for_mime("image/png"), b"PNG").unwrap();
        assert!(p.ends_with("logo.png"), "got {p}");
        assert_eq!(std::fs::read(&p).unwrap(), b"PNG");
        std::fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn write_staged_keeps_existing_extension_and_names_empty_image() {
        let root = scratch("keep");
        let p = write_staged(&root, 1, "pic.jpg", "png", b"x").unwrap();
        assert!(p.ends_with("pic.jpg"), "got {p}");
        let q = write_staged(&root, 2, "   ", "png", b"y").unwrap();
        assert!(q.ends_with("image.png"), "got {q}");
        std::fs::remove_dir_all(&root).ok();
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

    #[test]
    fn existing_paths_keeps_only_files_that_exist() {
        let root = scratch("exist");
        let real = write_staged(&root, 3, "a.png", "", b"z").unwrap();
        let gone = root
            .join("nope")
            .join("x.png")
            .to_string_lossy()
            .to_string();
        assert_eq!(existing_paths(vec![real.clone(), gone]), vec![real]);
        std::fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn sweep_removes_orphans_but_keeps_referenced() {
        let root = scratch("sweep");
        let keep = write_staged(&root, 0xaa, "keep.png", "", b"1").unwrap();
        let orphan = write_staged(&root, 0xbb, "orphan.png", "", b"2").unwrap();
        let set: HashSet<String> = [keep.clone()].into_iter().collect();
        // grace 0: nothing counts as "young", so the orphan is eligible immediately.
        assert_eq!(sweep_dir(&root, &set, Duration::ZERO), 1);
        assert!(Path::new(&keep).exists());
        assert!(!Path::new(&orphan).exists());
        assert!(root.join("aa").exists()); // referenced entry's subdir stays
        assert!(!root.join("bb").exists()); // emptied subdir is pruned
        std::fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn sweep_grace_spares_fresh_files() {
        let root = scratch("grace");
        let fresh = write_staged(&root, 0xcc, "fresh.png", "", b"3").unwrap();
        // a just-written file is too young to reclaim even when unreferenced.
        assert_eq!(
            sweep_dir(&root, &HashSet::new(), Duration::from_secs(3600)),
            0
        );
        assert!(Path::new(&fresh).exists());
        std::fs::remove_dir_all(&root).ok();
    }

    // Note: the quickboard-clip layout (root/<stamp:x>/clip.png) is the same shape
    // `write_staged` produces, so `sweep_removes_orphans_but_keeps_referenced` above
    // already proves `sweep_dir` handles it (reaps the orphan stamp subdir, keeps
    // the referenced one). The tests below cover the flat quickboard-drag layout.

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

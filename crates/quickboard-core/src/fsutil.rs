//! Crash-safe file writes: temp file, fsync, rename, fsync the folder.
//!
//! A reader sees either the old file or the new one, never a torn mix. A temp
//! file left by a crash is named `.<target>.tmp-<uuid>` and is removed by the
//! startup sweep.

use std::fs::File;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use crate::failpoint;

/// The temp-file prefix [`atomic_write`] uses for `target`.
pub(crate) fn temp_prefix(target_name: &str) -> String {
    format!(".{target_name}.tmp-")
}

fn temp_path(target: &Path) -> io::Result<PathBuf> {
    let dir = target
        .parent()
        .ok_or_else(|| io::Error::other("target has no parent folder"))?;
    let name = target
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or_else(|| io::Error::other("target has no file name"))?;
    Ok(dir.join(format!("{}{}", temp_prefix(name), uuid::Uuid::new_v4())))
}

/// Replace `target` with `bytes` atomically.
pub(crate) fn atomic_write(target: &Path, bytes: &[u8]) -> io::Result<()> {
    write_with(target, |f| {
        let half = bytes.len() / 2;
        f.write_all(&bytes[..half])?;
        failpoint::hit(failpoint::ATOMIC_WRITE_MID)?;
        f.write_all(&bytes[half..])
    })
}

/// Create `target` atomically from whatever `fill` writes into the temp file.
/// On failure the temp file is removed (a crash leaves it to the sweep).
pub(crate) fn write_with(
    target: &Path,
    fill: impl FnOnce(&mut File) -> io::Result<()>,
) -> io::Result<()> {
    let dir = target
        .parent()
        .ok_or_else(|| io::Error::other("target has no parent folder"))?;
    std::fs::create_dir_all(dir)?;
    let tmp = temp_path(target)?;
    let res = (|| {
        let mut f = File::create(&tmp)?;
        fill(&mut f)?;
        f.sync_all()?;
        drop(f);
        std::fs::rename(&tmp, target)?;
        sync_dir(dir)
    })();
    if let Err(e) = &res {
        if failpoint::is_crash(e) {
            // Simulated process death: leave the temp file behind, as a real
            // crash would.
            return res;
        }
        let _ = std::fs::remove_file(&tmp);
    }
    res
}

/// fsync a folder so a rename or delete inside it is durable.
pub(crate) fn sync_dir(dir: &Path) -> io::Result<()> {
    #[cfg(unix)]
    {
        File::open(dir)?.sync_all()
    }
    #[cfg(not(unix))]
    {
        let _ = dir;
        Ok(())
    }
}

/// Rename `from` to `to` and make it durable.
pub(crate) fn durable_rename(from: &Path, to: &Path) -> io::Result<()> {
    std::fs::rename(from, to)?;
    if let Some(dir) = to.parent() {
        sync_dir(dir)?;
    }
    Ok(())
}

/// Milliseconds since the Unix epoch.
pub(crate) fn now_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

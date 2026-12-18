//! `quickboard --import-from <data dir>`: copy the owner's real data into the dogfood app.
//!
//! The only code in this crate that reads the installed app's keychain service (`quickboard`).
//! The owner runs it by hand; reading the entry may show a keychain prompt.
//!
//! 1. Read the real DEK first, so a denied prompt stops the import before anything is copied.
//! 2. Copy the data folder to a temporary sibling of the dogfood folder, then rename it into
//!    place, so a failed copy never leaves a half folder behind. The dogfood folder must not
//!    exist or be empty: an import never overwrites dogfood data.
//! 3. Store the DEK under the dogfood service. If that fails, remove the copied folder.
//! 4. Open the copy with the dogfood key to prove it reads (this migrates the copy, never the
//!    original).
//!
//! Quit the installed Quickboard first, so its database isn't mid-write while it's copied.

use std::fs;
use std::path::{Path, PathBuf};

use quickboard_core::{Core, Paths};
use zeroize::Zeroizing;

use crate::identity::Identity;
use crate::keys::{decode_key, CredentialKeys};

/// The installed app's keychain service and account (the Tauri app's `keyring_dek`).
const REAL_SERVICE: &str = "quickboard";
const REAL_ACCOUNT: &str = "dek";
/// The database file a Quickboard data folder holds.
const DB_FILE: &str = "quickboard.db";

#[derive(Debug)]
pub struct ImportReport {
    pub destination: PathBuf,
    pub files: usize,
    pub items: usize,
}

/// Import `source` into `identity`'s data folder and keychain service.
pub fn import_from(source: &Path, identity: &Identity) -> Result<ImportReport, String> {
    let destination = identity
        .data_dir()
        .ok_or("no home folder to keep the dogfood data in")?;
    let source = source
        .canonicalize()
        .map_err(|e| format!("{}: {e}", source.display()))?;
    check_paths(&source, &destination, identity)?;

    let raw = Zeroizing::new(
        CredentialKeys::system(REAL_SERVICE, REAL_ACCOUNT)
            .read_raw()
            .map_err(|e| format!("couldn't read the installed app's key: {e}"))?
            .ok_or("the installed app's keychain entry (quickboard / dek) doesn't exist")?,
    );
    decode_key(&raw).map_err(|e| format!("the installed app's key is unusable: {e}"))?;

    let files = copy_into_place(&source, &destination)?;
    let dogfood_keys = CredentialKeys::system(identity.keychain_service, identity.keychain_account);
    if let Err(e) = dogfood_keys.write_raw(&raw) {
        let _ = fs::remove_dir_all(&destination);
        return Err(format!("couldn't store the key for the dogfood app: {e}"));
    }
    let core = Core::open(Paths::new(&destination), &dogfood_keys)
        .map_err(|e| format!("the copy doesn't open with the copied key: {e}"))?;
    let items = core.list_items()?.len();
    Ok(ImportReport {
        destination,
        files,
        items,
    })
}

fn check_paths(source: &Path, destination: &Path, identity: &Identity) -> Result<(), String> {
    if identity.keychain_service == REAL_SERVICE {
        return Err("refusing to import into the installed app's own keychain entry".into());
    }
    if !source.join(DB_FILE).is_file() {
        return Err(format!(
            "{} isn't a Quickboard data folder (no {DB_FILE})",
            source.display()
        ));
    }
    if destination.starts_with(source) || source.starts_with(destination) {
        return Err("the source and the dogfood folder overlap".into());
    }
    let occupied = fs::read_dir(destination)
        .map(|mut entries| entries.next().is_some())
        .unwrap_or(false);
    if occupied {
        return Err(format!(
            "{} already holds dogfood data; move it away first (an import never overwrites it)",
            destination.display()
        ));
    }
    Ok(())
}

/// Copy `source` to a temporary sibling of `destination`, then rename it into place. Returns
/// how many files were copied.
fn copy_into_place(source: &Path, destination: &Path) -> Result<usize, String> {
    let parent = destination
        .parent()
        .ok_or("the dogfood folder has no parent")?;
    fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
    let staging = tempfile::Builder::new()
        .prefix(".quickboard-import-")
        .tempdir_in(parent)
        .map_err(|e| format!("{}: {e}", parent.display()))?;
    let copy = staging.path().join("data");
    let files = copy_dir(source, &copy)?;
    // An empty dogfood folder (left by an earlier run) is replaced; `check_paths` refused a full one.
    if destination.exists() {
        fs::remove_dir(destination).map_err(|e| format!("{}: {e}", destination.display()))?;
    }
    fs::rename(&copy, destination).map_err(|e| format!("{}: {e}", destination.display()))?;
    Ok(files)
}

/// Copy files and folders, skipping symlinks and anything else that isn't plain.
fn copy_dir(from: &Path, to: &Path) -> Result<usize, String> {
    fs::create_dir_all(to).map_err(|e| format!("{}: {e}", to.display()))?;
    let mut files = 0;
    for entry in fs::read_dir(from).map_err(|e| format!("{}: {e}", from.display()))? {
        let entry = entry.map_err(|e| e.to_string())?;
        let kind = entry.file_type().map_err(|e| e.to_string())?;
        let target = to.join(entry.file_name());
        if kind.is_dir() {
            files += copy_dir(&entry.path(), &target)?;
        } else if kind.is_file() {
            fs::copy(entry.path(), &target)
                .map_err(|e| format!("{}: {e}", entry.path().display()))?;
            files += 1;
        }
    }
    Ok(files)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn refuses_folders_without_a_database_and_occupied_destinations() {
        let src = tempfile::tempdir().unwrap();
        let dst = tempfile::tempdir().unwrap();
        let id = crate::identity::DOGFOOD;
        assert!(check_paths(src.path(), &dst.path().join("new"), &id).is_err());
        fs::write(src.path().join(DB_FILE), b"x").unwrap();
        assert!(check_paths(src.path(), &dst.path().join("new"), &id).is_ok());
        fs::write(dst.path().join("quickboard.db"), b"y").unwrap();
        assert!(check_paths(src.path(), dst.path(), &id).is_err());
        let real = Identity {
            keychain_service: REAL_SERVICE,
            ..id
        };
        assert!(check_paths(src.path(), &dst.path().join("new"), &real).is_err());
    }

    #[test]
    fn copies_a_tree_and_renames_it_into_place() {
        let src = tempfile::tempdir().unwrap();
        fs::write(src.path().join(DB_FILE), b"db").unwrap();
        fs::create_dir(src.path().join("blobs")).unwrap();
        fs::write(src.path().join("blobs").join("a"), b"blob").unwrap();
        let parent = tempfile::tempdir().unwrap();
        let dst = parent.path().join("dogfood");
        assert_eq!(copy_into_place(src.path(), &dst).unwrap(), 2);
        assert_eq!(fs::read(dst.join("blobs").join("a")).unwrap(), b"blob");
        // Nothing but the destination is left in the parent.
        assert_eq!(fs::read_dir(parent.path()).unwrap().count(), 1);
    }
}

//! The built `quickboard` binary run headless by Rune's own tooling (`--script`, `--tree`,
//! `--snap`, `--window`): the registered global shortcuts fire through Rune's shortcut service,
//! and the three windows render to PNG.
//!
//! Snapshots land in `crates/quickboard-app/snapshots/` (gitignored).

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const BIN: &str = env!("CARGO_BIN_EXE_quickboard");

/// Wait (in real time) for core to open and the item list to appear.
const WAIT_FOR_ITEMS: &str = r#"{"t":0.05,"key":"items","wait_s":15}"#;
/// Open Summon with its hotkey, then wait for its search field and focus it (a bare `"key"`
/// step would tap the element; `focus_key` only waits and focuses).
/// Open the Tray with its hotkey and wait for its list (core opens in the background).
const OPEN_TRAY: [&str; 2] = [
    r#"{"t":0.3,"shortcut":"ctrl+alt+shift+space"}"#,
    r#"{"t":0.35,"key":"tray-list","wait_s":15}"#,
];
const OPEN_SUMMON: [&str; 2] = [
    r#"{"t":0.3,"shortcut":"ctrl+alt+space"}"#,
    r#"{"t":0.35,"focus_key":"summon-query","wait_s":15,"ring":false}"#,
];

fn scratch() -> tempfile::TempDir {
    tempfile::tempdir().unwrap()
}

fn write_script(dir: &Path, name: &str, steps: &[&str]) -> PathBuf {
    let path = dir.join(name);
    std::fs::write(&path, format!("[{}]", steps.join(","))).unwrap();
    path
}

fn run(args: &[&std::ffi::OsStr]) -> Output {
    let out = Command::new(BIN)
        .arg("--demo")
        .args(args)
        .env("RUNE_CREDENTIALS", "memory")
        .env("RUNE_LOGIN_ITEM", "memory")
        .output()
        .expect("run quickboard");
    if !out.status.success() {
        eprintln!("stdout:\n{}", String::from_utf8_lossy(&out.stdout));
        eprintln!("stderr:\n{}", String::from_utf8_lossy(&out.stderr));
    }
    out
}

/// Run `steps`, then return the board's tree as text.
fn board_tree_after(steps: &[&str]) -> String {
    let dir = scratch();
    let script = write_script(dir.path(), "script.json", steps);
    let tree = dir.path().join("tree.json");
    let out = run(&[
        "--script".as_ref(),
        script.as_os_str(),
        "--tree".as_ref(),
        tree.as_os_str(),
    ]);
    assert!(out.status.success(), "scripted run failed");
    std::fs::read_to_string(tree).unwrap()
}

#[test]
fn the_registered_hotkeys_toggle_the_panels() {
    let summon = r#"{"t":0.3,"shortcut":"ctrl+alt+space"}"#;
    let summon_again = r#"{"t":0.5,"shortcut":"ctrl+alt+space"}"#;
    let tray = r#"{"t":0.5,"shortcut":"ctrl+alt+shift+space"}"#;

    assert!(board_tree_after(&[WAIT_FOR_ITEMS, summon]).contains("Summon shown · Tray hidden"));
    assert!(board_tree_after(&[WAIT_FOR_ITEMS, summon, summon_again])
        .contains("Summon hidden · Tray hidden"));
    // Showing the Tray takes focus from Summon, which hides on blur like the Tauri panel.
    assert!(
        board_tree_after(&[WAIT_FOR_ITEMS, summon, tray]).contains("Summon hidden · Tray shown")
    );
}

#[test]
fn dogfood_leaves_the_installed_apps_hotkeys_alone() {
    let dir = scratch();
    for chord in ["alt+space", "alt+shift+space"] {
        let step = format!(r#"{{"t":0.3,"shortcut":"{chord}"}}"#);
        let script = write_script(dir.path(), "script.json", &[WAIT_FOR_ITEMS, &step]);
        let out = run(&["--script".as_ref(), script.as_os_str()]);
        assert!(
            !out.status.success(),
            "{chord} must not be registered by the dogfood build"
        );
        assert!(String::from_utf8_lossy(&out.stderr).contains("unknown shortcut registration"));
    }
}

#[test]
fn snapshots_of_the_three_windows() {
    let dir = scratch();
    let wait = write_script(dir.path(), "wait.json", &[WAIT_FOR_ITEMS]);
    let open = write_script(dir.path(), "open.json", &OPEN_SUMMON);
    let tray = write_script(dir.path(), "tray.json", &OPEN_TRAY);
    let snapshots = Path::new(env!("CARGO_MANIFEST_DIR")).join("snapshots");
    std::fs::create_dir_all(&snapshots).unwrap();
    for window in ["main", "summon", "tray"] {
        let png = snapshots.join(format!("{window}.png"));
        let _ = std::fs::remove_file(&png);
        let script = match window {
            "summon" => &open,
            "tray" => &tray,
            _ => &wait,
        };
        let out = run(&[
            "--script".as_ref(),
            script.as_os_str(),
            "--window".as_ref(),
            window.as_ref(),
            "--snap".as_ref(),
            png.as_os_str(),
        ]);
        assert!(out.status.success(), "snapshot of {window} failed");
        let bytes = std::fs::read(&png).unwrap();
        assert!(bytes.starts_with(b"\x89PNG"), "{window}.png is a PNG");
    }
}

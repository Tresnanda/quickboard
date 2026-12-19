//! The production app's first launch after the Tauri app, headless, on a temp home folder: the
//! Tauri LaunchAgent becomes Rune's login item (Rune's in-memory login-item backend), WebKit
//! leftovers go, and core's flag makes it a one-time step.

mod support;

use std::path::Path;
use std::sync::Arc;

use quickboard_app::app;
use quickboard_app::cutover::{tauri_launch_agent, LoginMove};
use quickboard_app::identity::PRODUCTION;
use quickboard_app::keys::MemoryKeys;
use quickboard_app::launch::{DataSource, Launch};
use quickboard_app::state::{AppState, Boot};
use rune::{Env, Runtime};
use support::*;

const AGENT: &str = "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<plist version=\"1.0\">\n  \
    <dict>\n  <key>Label</key>\n  <string>quickboard</string>\n  <key>ProgramArguments</key>\n  \
    <array><string>/Applications/quickboard.app/Contents/MacOS/quickboard</string>\
    <string>--hidden</string></array>\n  <key>RunAtLoad</key>\n  <true/>\n  </dict>\n</plist>";

fn put(path: &Path) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, AGENT).unwrap();
}

fn production(
    data: &Path,
    keys: &Arc<MemoryKeys>,
    home: &Path,
    fakes: &Fakes,
) -> Runtime<AppState> {
    let mut launch = Launch::new(
        PRODUCTION,
        DataSource::Folder {
            data_dir: data.to_owned(),
            keys: keys.clone(),
        },
        fakes.platform(),
    );
    launch.menu_bar = false;
    launch.cutover_home = Some(home.to_owned());
    let mut rt = app::build(launch).headless_runtime(app::BOARD_SIZE, Env::new(false, 1.0));
    wait_for(&mut rt, "core to open", |s| s.boot == Boot::Ready);
    rt
}

#[test]
fn the_tauri_login_item_moves_once_and_webkit_leftovers_go() {
    let home = tempfile::tempdir().unwrap();
    let data = tempfile::tempdir().unwrap();
    let keys = Arc::new(MemoryKeys::default());
    let agent = tauri_launch_agent(home.path());
    put(&agent);
    let lib = home.path().join("Library");
    let cache = lib.join("Caches/tech.treshnanda.quickboard/WebKit/NetworkCache");
    std::fs::create_dir_all(&cache).unwrap();

    let fakes = Fakes::new(true);
    let mut rt = production(&data.path().join("data"), &keys, home.path(), &fakes);
    wait_for(&mut rt, "the cutover", |s| s.cutover.is_some());
    let outcome = rt.state.cutover.clone().unwrap();
    assert_eq!(outcome.login, LoginMove::Moved);
    assert!(!agent.exists(), "the Tauri agent is gone");
    assert!(!cache.exists(), "WebKit's cache is gone");
    assert!(
        quickboard_app::login::status(&PRODUCTION).is_enabled(),
        "Rune's login item is on"
    );
    wait_for(&mut rt, "the menu's Open at Login", |s| {
        s.launch_at_login == Some(true)
    });
    let core = rt.state.core.clone().unwrap();
    assert!(core.flags().unwrap().tauri_cutover, "recorded in core");
    drop(rt);
    drop(core);

    // A later launch: the flag is set, so nothing runs, even if an agent shows up again.
    put(&agent);
    let mut rt = production(&data.path().join("data"), &keys, home.path(), &fakes);
    run_for(&mut rt, 0.5);
    assert!(rt.state.cutover.is_none() && !rt.state.cutover_started);
    assert!(agent.exists());
}

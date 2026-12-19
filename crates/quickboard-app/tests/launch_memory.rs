//! A hidden launch: a login launch (`--hidden`) opens no native window until the board is asked
//! for (it kept a core busy on macOS), yet Summon and the Tray work.

mod support;

use quickboard_app::app::{self, on_summon_hotkey};
use quickboard_app::identity::DOGFOOD;
use quickboard_app::launch::{DataSource, Launch};
use quickboard_app::state::{Boot, SUMMON};
use rune::Env;
use support::*;

fn launch(fakes: &Fakes, hidden: bool) -> Launch {
    let mut launch = Launch::new(DOGFOOD, DataSource::Demo, fakes.platform());
    launch.menu_bar = false;
    launch.hidden = hidden;
    launch.demo_flags.ax_granted = Some(true);
    launch
}

#[test]
fn a_hidden_launch_opens_no_window_until_the_board_is_asked_for() {
    let fakes = Fakes::new(true);
    assert!(
        !app::build(launch(&fakes, true)).opens_at_launch(),
        "a hidden launch makes no native window, so nothing can draw or wake for it"
    );
    assert!(app::build(launch(&fakes, false)).opens_at_launch());
}

#[test]
fn summon_works_after_a_hidden_launch() {
    let fakes = Fakes::new(true);
    let mut rt =
        app::build(launch(&fakes, true)).headless_runtime(app::BOARD_SIZE, Env::new(false, 1.0));
    wait_for(&mut rt, "core to open", |s| s.boot == Boot::Ready);
    rt.update(on_summon_hotkey);
    settle(&mut rt);
    assert!(rt.state.summon_open);
    assert_eq!(shown(&rt), [SUMMON]);
    wait_for(&mut rt, "thumbnails", |s| s.thumbs.settled());
}

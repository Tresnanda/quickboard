//! A hidden launch and the pictures' memory: a login launch (`--hidden`) opens no native window
//! until the board is asked for (it kept a core busy on macOS), yet Summon and the Tray work;
//! and every picture decodes at the size it's drawn, never whole.

mod support;

use quickboard_app::app::{self, on_summon_hotkey};
use quickboard_app::board::covers::PHOTO_MAX_PT;
use quickboard_app::board::px;
use quickboard_app::demo::heavy;
use quickboard_app::identity::DOGFOOD;
use quickboard_app::launch::{DataSource, Launch};
use quickboard_app::state::{AppState, Boot, SUMMON};
use quickboard_core::appearance::OwnerKind;
use rune::{Env, Runtime};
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

/// A 1800 × 1200 screenshot, PNG.
fn screenshot_png() -> Vec<u8> {
    let (w, h) = (1800, 1200);
    rune::image::encode_png_rgba8(w, h, &heavy::screenshot(w, h, 7)).unwrap()
}

/// A 1600 × 1000 photo, JPEG.
fn photo_jpeg() -> Vec<u8> {
    let (w, h) = (1600, 1000);
    rune::image::encode_jpeg_rgb8(w, h, &heavy::photo(w, h, 9), 85).unwrap()
}

fn decoded(rt: &Runtime<AppState>, key: &str) -> [u32; 2] {
    rt.state.ui.covers.get(key).and_then(|i| i.size()).unwrap()
}

#[test]
fn pictures_decode_at_the_size_they_are_drawn() {
    let fakes = Fakes::new(true);
    let mut rt = demo(&fakes);
    let core = rt.state.core.clone().unwrap();
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("Screenshot.png");
    std::fs::write(&path, screenshot_png()).unwrap();
    let id = core
        .add_file_item(
            "Big shot",
            "Travel",
            "Personal",
            false,
            &path.to_string_lossy(),
        )
        .unwrap();
    let travel = core
        .list_categories()
        .unwrap()
        .into_iter()
        .find(|c| c.name == "Travel")
        .unwrap();
    let url = quickboard_core::files::to_data_url("image/jpeg", &photo_jpeg());
    core.set_cover(OwnerKind::Category, &travel.id, Some(&url))
        .unwrap();

    // The row thumbnail: the 36 pt tile at 2×, not 1800 × 1200.
    wait_for(&mut rt, "the thumbnail", |s| s.thumbs.get(&id).is_some());
    let [w, h] = rt.state.thumbs.get(&id).unwrap().size().unwrap();
    let tile = (quickboard_theme::space::SUMMON_TILE * 2.0).ceil() as u32;
    assert!(w <= tile && h <= tile, "thumbnail {w}×{h}");

    // The folder card's cover: covers the card's pixels, keeps its shape.
    let (key, _) = rt.state.folder_cover("Travel", px::FOLDER).unwrap();
    wait_for(&mut rt, "the cover", |s| {
        s.ui.covers.get(&key).is_some() && s.ui.covers.settled()
    });
    let [w, h] = decoded(&rt, &key);
    assert!(
        (w == px::FOLDER.0 || h == px::FOLDER.1) && w >= px::FOLDER.0 && h >= px::FOLDER.1,
        "cover {w}×{h}"
    );
    assert!(
        (w as f32 / h as f32 - 1.6).abs() < 0.01,
        "the photo's shape: {w}×{h}"
    );

    // The detail card's photo: as big as its full-size preview draws it, which reads the
    // photo's own size.
    rt.update(move |s, _| s.open_detail(&id));
    let key = format!("photo:{}", rt.state.ui.detail.as_ref().unwrap().id);
    wait_for(&mut rt, "the photo", |s| s.ui.covers.get(&key).is_some());
    let photo = rt.state.ui.covers.get(&key).unwrap();
    let [w, h] = photo.size().unwrap();
    assert_eq!([w, h], [(PHOTO_MAX_PT[0] * 2.0) as u32, 960], "photo");
    assert_eq!(photo.intrinsic_size(), Some([1800.0, 1200.0]));
}

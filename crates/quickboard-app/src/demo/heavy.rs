//! A dataset the size of a real board, for measuring memory and CPU (`QUICKBOARD_DEMO=heavy`).
//!
//! It matches the owner's data that the first Mac QA ran on: 51 Items in 7 folders (12 of them
//! 3–4 MP screenshots and photos), a cover photo on every folder and a profile photo, 100 clips
//! (20 of them 2 MP screenshots), and 34 Tray entries in 4 lanes (20 of them images). The
//! pictures are drawn here, deterministically, at the sizes and compression real screenshots and
//! photos have, so a decode costs what a real one does.
//!
//! Drawing and encoding ~60 pictures takes a while, so a run with `QUICKBOARD_DEMO_DIR` keeps the
//! seeded folder and reopens it next time ([`crate::launch::DemoFlags::dir`]).

use std::sync::Mutex;

use quickboard_core::appearance::OwnerKind;
use quickboard_core::platform::{Capture, ChangeCount, Pasteboard, PasteboardError};
use quickboard_core::{Core, ProfilePatch, SettingsPatch};

/// The folders, each in an environment.
const FOLDERS: [(&str, &str); 7] = [
    ("Engineering", "Work"),
    ("Design", "Work"),
    ("Clients", "Work"),
    ("Rituals", "Work"),
    ("Travel", "Personal"),
    ("Recipes", "Personal"),
    ("Documents", "Personal"),
];

pub const ITEMS: usize = 51;
pub const IMAGE_ITEMS: usize = 12;
pub const CLIPS: usize = 100;
pub const IMAGE_CLIPS: usize = 20;
pub const TRAY_ENTRIES: usize = 34;
pub const TRAY_IMAGES: usize = 20;
const LANES: [&str; 4] = ["Launch", "Refs", "Bugs", "Later"];

/// A small deterministic generator (xorshift64*).
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(0x2545_f491_4f6c_dd1d)
    }
    fn below(&mut self, n: u32) -> u32 {
        (self.next() % u64::from(n.max(1))) as u32
    }
}

/// A screenshot-like RGBA picture: flat panels, a title bar, and rows of "text" (short runs of
/// dark pixels), which PNG compresses about as well as a real UI capture.
pub fn screenshot(w: u32, h: u32, seed: u64) -> Vec<u8> {
    let mut rng = Rng(seed | 1);
    let bg = [
        230 + rng.below(25) as u8,
        230 + rng.below(25) as u8,
        235 + rng.below(20) as u8,
    ];
    let mut px = [bg[0], bg[1], bg[2], 255].repeat((w * h) as usize);
    let fill = |px: &mut [u8], x0: u32, y0: u32, x1: u32, y1: u32, c: [u8; 3]| {
        for y in y0.min(h)..y1.min(h) {
            let row = (y * w) as usize * 4;
            for x in x0.min(w)..x1.min(w) {
                let i = row + x as usize * 4;
                px[i..i + 3].copy_from_slice(&c);
            }
        }
    };
    // Title bar and sidebar.
    fill(&mut px, 0, 0, w, h / 24, [210, 210, 214]);
    let side = w / 5;
    fill(&mut px, 0, h / 24, side, h, [243, 242, 246]);
    // Panels of colour.
    for _ in 0..6 {
        let (x, y) = (side + rng.below(w - side), rng.below(h));
        let (pw, ph) = (60 + rng.below(w / 3), 40 + rng.below(h / 4));
        let c = [
            rng.below(256) as u8,
            rng.below(256) as u8,
            rng.below(256) as u8,
        ];
        fill(&mut px, x, y, x + pw, y + ph, c);
    }
    // Text: rows of glyph-sized runs with anti-aliased edges.
    let line = 22;
    let mut y = h / 24 + 16;
    while y + 14 < h {
        let mut x = if rng.below(3) == 0 { 16 } else { side + 24 };
        let end = (x + 200 + rng.below(w / 2)).min(w - 8);
        while x < end {
            let word = 3 + rng.below(9);
            for _ in 0..word {
                let gw = 5 + rng.below(4);
                for gy in 0..12 {
                    for gx in 0..gw {
                        if rng.below(3) == 0 {
                            let v = 20 + rng.below(120) as u8;
                            let i = (((y + gy) * w + x + gx) as usize) * 4;
                            if i + 3 < px.len() {
                                px[i..i + 3].copy_from_slice(&[v, v, v + 10]);
                            }
                        }
                    }
                }
                x += gw + 1;
            }
            x += 6;
        }
        y += line;
    }
    px
}

/// A photo-like RGB picture: smooth colour fields with grain, which JPEG compresses about as well
/// as a phone photo.
pub fn photo(w: u32, h: u32, seed: u64) -> Vec<u8> {
    let mut rng = Rng(seed | 1);
    let (a, b) = (
        [rng.below(256), rng.below(256), rng.below(256)],
        [rng.below(256), rng.below(256), rng.below(256)],
    );
    let mut px = Vec::with_capacity((w * h * 3) as usize);
    for y in 0..h {
        for x in 0..w {
            let t = (x + y) as f32 / (w + h) as f32;
            let wave = ((x as f32 / 37.0).sin() * (y as f32 / 53.0).cos() * 24.0) as i32;
            for c in 0..3 {
                let v = a[c] as f32 * (1.0 - t) + b[c] as f32 * t;
                let grain = rng.below(17) as i32 - 8;
                px.push((v as i32 + wave + grain).clamp(0, 255) as u8);
            }
        }
    }
    px
}

fn png(w: u32, h: u32, seed: u64) -> Result<Vec<u8>, String> {
    rune::image::encode_png_rgba8(w, h, &screenshot(w, h, seed)).map_err(|e| e.0)
}

fn jpeg(w: u32, h: u32, seed: u64) -> Result<Vec<u8>, String> {
    rune::image::encode_jpeg_rgb8(w, h, &photo(w, h, seed), 85).map_err(|e| e.0)
}

/// Screenshot sizes a Retina Mac makes: full screen, a window, a region.
const SHOT_SIZES: [(u32, u32); 3] = [(2560, 1600), (2048, 1280), (1800, 1200)];

/// Fill an empty core with the heavy dataset.
pub fn seed(core: &Core) -> Result<(), String> {
    for env in ["Work", "Personal"] {
        core.create_environment(env)?;
    }
    let files = tempfile::tempdir().map_err(|e| format!("demo files: {e}"))?;
    let mut seed_n = 1u64;
    let mut next_seed = || {
        seed_n += 1;
        seed_n * 0x9e37_79b9
    };
    for i in 0..ITEMS {
        let (category, env) = FOLDERS[i % FOLDERS.len()];
        let label = format!("{category} note {i}");
        if i < IMAGE_ITEMS {
            let path = if i % 3 == 2 {
                let p = files.path().join(format!("photo-{i}.jpg"));
                std::fs::write(&p, jpeg(2400, 1600, next_seed())?).map_err(|e| e.to_string())?;
                p
            } else {
                let (w, h) = SHOT_SIZES[i % SHOT_SIZES.len()];
                let p = files.path().join(format!("Screenshot {i}.png"));
                std::fs::write(&p, png(w, h, next_seed())?).map_err(|e| e.to_string())?;
                p
            };
            let label = format!("{category} shot {i}");
            core.add_file_item(&label, category, env, false, &path.to_string_lossy())?;
        } else {
            let value = format!(
                "{label}: {}",
                "lorem ipsum dolor sit amet ".repeat(1 + i % 5)
            );
            core.add_text_item(&label, category, env, i % 17 == 0, &value)?;
        }
    }
    // A cover photo on every folder, and a profile photo.
    for c in core.list_categories()? {
        let url =
            quickboard_core::files::to_data_url("image/jpeg", &jpeg(1600, 1000, next_seed())?);
        core.set_cover(OwnerKind::Category, &c.id, Some(&url))?;
    }
    let url = quickboard_core::files::to_data_url("image/jpeg", &jpeg(1200, 1200, next_seed())?);
    core.update_profile(ProfilePatch {
        photo: Some(Some(url)),
        ..ProfilePatch::default()
    })?;
    seed_clips(core, &mut next_seed)?;
    // The Tray: staged image clips, dropped screenshots and text, in four lanes.
    for lane in LANES {
        core.tray_add_lane(lane)?;
    }
    let image_clips: Vec<String> = core
        .list_clips()?
        .into_iter()
        .filter(|c| c.kind == quickboard_core::ClipKind::Image)
        .map(|c| c.id)
        .collect();
    for i in 0..TRAY_ENTRIES {
        let lane = Some(LANES[i % LANES.len()]);
        if i < TRAY_IMAGES / 2 {
            core.tray_add_clip(&image_clips[i % image_clips.len()], lane, false)?;
        } else if i < TRAY_IMAGES {
            let (w, h) = SHOT_SIZES[i % SHOT_SIZES.len()];
            let url = quickboard_core::files::to_data_url("image/png", &png(w, h, next_seed())?);
            core.tray_add_data_url(&url, &format!("Shot {i}.png"), &format!("Shot {i}"), lane)?;
        } else {
            core.tray_add_text(
                &format!("Note {i}"),
                "Sounds good, Thursday.",
                false,
                lane,
                false,
            )?;
        }
    }
    core.update_flags(quickboard_core::FlagsPatch {
        onboarded: Some(true),
        recovery_nudged: Some(true),
        ..Default::default()
    })?;
    Ok(())
}

/// Copy [`CLIPS`] clips in, as the watcher records them: history on, polls of a pasteboard
/// another app keeps writing.
fn seed_clips(core: &Core, next_seed: &mut impl FnMut() -> u64) -> Result<(), String> {
    core.update_settings(SettingsPatch {
        clipboard_history: Some(true),
        ..SettingsPatch::default()
    })?;
    let pb = Scripted::default();
    core.poll_clipboard(&pb, None)?;
    for i in 0..CLIPS {
        let capture = if i % (CLIPS / IMAGE_CLIPS) == 0 {
            Capture::ImagePng(png(1920, 1200, next_seed())?)
        } else {
            Capture::Text(format!(
                "clip {i}: npm run test -- --watch {}",
                "x".repeat(i % 40)
            ))
        };
        pb.copy(capture);
        core.poll_clipboard(&pb, Some("Terminal"))?;
    }
    Ok(())
}

#[derive(Default)]
struct Scripted {
    state: Mutex<(ChangeCount, Option<Capture>)>,
}

impl Scripted {
    fn copy(&self, c: Capture) {
        let mut s = self.state.lock().unwrap_or_else(|e| e.into_inner());
        s.0 += 1;
        s.1 = Some(c);
    }
}

impl Pasteboard for Scripted {
    fn write_text(&self, _text: &str) -> Result<ChangeCount, PasteboardError> {
        Err(PasteboardError("read-only".into()))
    }
    fn write_image(&self, _bytes: &[u8]) -> Result<ChangeCount, PasteboardError> {
        Err(PasteboardError("read-only".into()))
    }
    fn change_count(&self) -> ChangeCount {
        self.state.lock().unwrap_or_else(|e| e.into_inner()).0
    }
    fn offered_types(&self) -> Vec<String> {
        Vec::new()
    }
    fn read(&self) -> Option<Capture> {
        self.state
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .1
            .clone()
    }
}

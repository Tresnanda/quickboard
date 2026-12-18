//! Spring presets, round-tripped through Rune's `Spring::new(duration, bounce)`,
//! against the 60 fps recordings in `reference/m0/recordings/`.
//!
//! The recordings measure pixel change, not the spring's value, so the checks
//! are bands rather than equalities:
//! - t90: within two frames of the model (the trigger lands about a frame
//!   before the first visible change);
//! - settle: the recording's duration ends when per-frame change drops below
//!   a pixel threshold, which depends on how far the element travels, so it
//!   must fall between the model's 5 % and 0.5 % settle times (± two frames);
//! - overshoot: the recording never shows more bounce than the model (opacity
//!   overshoot is clamped at 1, so it can show less).

use std::fs;
use std::path::Path;

use quickboard_theme::motion::{exact, Curve, Preset, Spring};

const FRAME: f64 = 1000.0 / 60.0;

struct Segment {
    t90_ms: f64,
    duration_ms: f64,
    overshoot: f64,
}

/// Pulls each segment's `t90_ms`, `duration_ms` and `overshoot` out of the
/// recording JSON (keys appear once per segment, in order).
fn segments(name: &str) -> Vec<Segment> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../reference/m0/recordings")
        .join(format!("{name}.json"));
    let json = fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let values = |key: &str| -> Vec<f64> {
        json.match_indices(&format!("\"{key}\":"))
            .map(|(at, k)| {
                let rest = json[at + k.len()..].trim_start();
                let end = rest
                    .find(|c: char| !(c.is_ascii_digit() || c == '.' || c == '-' || c == 'e'))
                    .unwrap();
                rest[..end].parse().unwrap()
            })
            .collect()
    };
    let (t90, duration, overshoot) = (values("t90_ms"), values("duration_ms"), values("overshoot"));
    assert_eq!(t90.len(), duration.len());
    assert_eq!(t90.len(), overshoot.len());
    t90.into_iter()
        .zip(duration)
        .zip(overshoot)
        .map(|((t90_ms, duration_ms), overshoot)| Segment {
            t90_ms,
            duration_ms,
            overshoot,
        })
        .collect()
}

/// The preset's spring after converting to Rune's (duration, bounce) and back.
fn via_rune(preset: &Preset) -> Spring {
    let Curve::Spring(spec) = preset.curve else {
        panic!("{} is not a spring", preset.name)
    };
    let rune = spec.rune();
    let back = rune.physics();
    let orig = spec.physics();
    assert!(
        (back.omega() - orig.omega()).abs() < 1e-9,
        "{}: ω drifted",
        preset.name
    );
    assert!(
        (back.zeta() - orig.zeta()).abs() < 1e-9,
        "{}: ζ drifted",
        preset.name
    );
    back
}

fn check(preset: &Preset, recording: &str, segment_indices: &[usize]) {
    let spring = via_rune(preset);
    let t90 = spring.time_to(0.9) * 1000.0;
    let settle_loose = spring.settle_time(0.05) * 1000.0;
    let settle_tight = spring.settle_time(0.005) * 1000.0;
    let segs = segments(recording);
    for &i in segment_indices {
        let s = &segs[i];
        let ctx = format!("{} vs {recording}[{i}]", preset.name);
        assert!(
            (t90 - s.t90_ms).abs() <= 2.0 * FRAME,
            "{ctx}: model t90 {t90:.0} ms, measured {} ms",
            s.t90_ms
        );
        assert!(
            s.duration_ms >= settle_loose - 2.0 * FRAME && s.duration_ms <= settle_tight + 2.0 * FRAME,
            "{ctx}: measured settle {} ms outside model band {settle_loose:.0}–{settle_tight:.0} ms",
            s.duration_ms
        );
        assert!(
            s.overshoot <= spring.overshoot() + 0.02,
            "{ctx}: measured overshoot {} > model {:.3}",
            s.overshoot,
            spring.overshoot()
        );
    }
}

#[test]
fn sel_matches_summon_arrow_navigation() {
    // SUM-15: five arrow presses, the selection card glides on SEL each time.
    check(&exact::SEL, "sum-arrow-nav", &[0, 1, 2, 3, 4]);
}

#[test]
fn tray_panel_spring_matches_tray_open() {
    // TRY-07: 440/30 on opacity, scale and y.
    check(&exact::SPRING_440_30, "tray-open-populated", &[0]);
}

#[test]
fn scope_pill_matches_category_chip_glide() {
    // SUM-10: 560/36 scope pill.
    check(&exact::SPRING_560_36, "sum-scope-category-pill", &[0]);
}

#[test]
fn lane_pill_matches_lane_switch() {
    // TRY-40: 520/36 lane pill.
    check(&exact::SPRING_520_36, "tray-lane-switch", &[0]);
}

#[test]
fn onboarding_knob_matches_toggle_on() {
    // ONB-33: knob layout spring 620/32, the off → on segment.
    check(&exact::KNOB, "onb-05-toggle-row-off-on", &[1]);
}

#[test]
fn model_numbers_used_in_the_docs() {
    // docs/design/motion.md quotes these; keep them honest.
    let sel = exact::SEL.rune_spring().unwrap();
    assert!((sel.duration - 0.134).abs() < 5e-4 && (sel.bounce + 0.218).abs() < 5e-4);
    let modal = exact::D_450_16.rune_spring().unwrap();
    assert!((modal.duration - 0.3234).abs() < 5e-4 && (modal.bounce - 0.16).abs() < 1e-6);
    let settle = exact::SETTLE.rune_spring().unwrap();
    assert!((settle.duration - 0.293).abs() < 5e-4 && (settle.bounce - 0.3006).abs() < 5e-4);
}

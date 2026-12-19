//! Motion from `quickboard_theme::motion::sites`: each animated part of a screen asks for its
//! catalog site (`"SUM-15"`) and gets Rune curves, from the v0.2.5 exact presets or from the
//! proposed canonical set, behind one switch.
//!
//! Reduced motion follows the canonical rule (`docs/design/motion.md`) in both sets: travel,
//! scale and blur land at once; opacity and colour take Rune's `REDUCED_FADE`; presses don't
//! scale. Rune applies the first two whenever a commit reduces motion (the OS setting, or the
//! app's Reduce Motion through `Cx::reduced_motion`); views drop press scales themselves.

use quickboard_theme::motion::canonical::Canonical;
use quickboard_theme::motion::{self as theme, site_by_id, Part};
use rune::{Anim, Curve, Easing, Spring};

/// A window of the app, for [`Cause`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Win {
    Main = 0,
    Summon = 1,
    Tray = 2,
}

/// Motion with a cause outside the window it shows in.
///
/// Rune animates a commit only when input in the same window caused it (or its `Tx` calls
/// `animated()`). Everything else lands in one frame: the global hotkeys, the app's poll, task
/// results, core's change events, and a change one window makes to state another window shows.
/// `tx.animated()` in those handlers only reaches the window the handler runs in.
///
/// So whoever causes such a change asks here for the windows that show it, and each window's
/// own poll takes its request and marks that window's next commit animated
/// ([`crate::app`]'s window polls). The commit that rebuilds for the change runs that poll in
/// the same frame, so it plays its transitions, layout springs and presence.
#[derive(Clone, Copy, Debug, Default)]
pub struct Cause {
    asked: [u64; 3],
    taken: [u64; 3],
}

impl Cause {
    /// The next commit in `win` animates.
    pub fn ask(&mut self, win: Win) {
        self.asked[win as usize] += 1;
    }

    /// The next commit in every window animates.
    pub fn ask_all(&mut self) {
        for a in &mut self.asked {
            *a += 1;
        }
    }

    /// Whether `win` was asked to animate since it last took a request (and take it).
    pub fn take(&mut self, win: Win) -> bool {
        let i = win as usize;
        let asked = self.asked[i] != self.taken[i];
        self.taken[i] = self.asked[i];
        asked
    }
}

/// Which presets the app animates with.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MotionSet {
    /// v0.2.5's own curves, site by site (`motion::exact`).
    Exact,
    /// The proposed smaller set (`motion::canonical`), awaiting the owner's approval.
    Canonical,
}

/// The set the app ships with. Flip to [`MotionSet::Exact`] if the canonical set is declined.
pub const DEFAULT_SET: MotionSet = MotionSet::Canonical;

impl MotionSet {
    /// [`DEFAULT_SET`], or `QUICKBOARD_MOTION=exact|canonical` (debug builds, for comparing the
    /// two in recordings).
    pub fn from_env() -> MotionSet {
        if cfg!(debug_assertions) {
            match std::env::var("QUICKBOARD_MOTION").as_deref() {
                Ok("exact") => return MotionSet::Exact,
                Ok("canonical") => return MotionSet::Canonical,
                _ => {}
            }
        }
        DEFAULT_SET
    }
}

/// One part's curves.
#[derive(Clone, Copy, Debug)]
pub struct PartMotion {
    pub enter: Anim,
    pub exit: Anim,
    /// Seconds after the trigger.
    pub delay: f32,
}

impl PartMotion {
    /// The enter curve as a spring, for APIs that only take one (layout and matched flights):
    /// a tween becomes a zero-bounce spring of its duration, an instant change `Spring::NONE`.
    pub fn enter_spring(&self) -> Spring {
        as_spring(self.enter.curve)
    }

    /// How long the exit takes to land, for parts that wait for another's exit
    /// (`AnimatePresence mode="wait"`).
    pub fn exit_duration(&self) -> f32 {
        logical_duration(self.exit.curve)
    }
}

/// The motion a window builds with: the set, and whether the app's Reduce Motion is on.
#[derive(Clone, Copy, Debug)]
pub struct Motion {
    pub set: MotionSet,
    /// The app's Settings → Reduce Motion (the OS setting reaches Rune by itself).
    pub reduce: bool,
}

impl Motion {
    pub fn new(set: MotionSet, reduce: bool) -> Motion {
        Motion { set, reduce }
    }

    /// Part `index` of catalog site `id`.
    ///
    /// Panics on an unknown id or index: sites are fixed data, so that's a typo in the view.
    pub fn part(&self, id: &str, index: usize) -> PartMotion {
        let site = site_by_id(id).unwrap_or_else(|| panic!("unknown motion site {id}"));
        let part = site
            .parts
            .get(index)
            .unwrap_or_else(|| panic!("{id} has no part {index}"));
        self.resolve(part)
    }

    fn resolve(&self, part: &Part) -> PartMotion {
        let exact = anim(part.preset.curve);
        let (enter, exit) = match self.set {
            MotionSet::Exact => (exact, exact),
            MotionSet::Canonical => canonical(part.canonical, exact),
        };
        PartMotion {
            enter,
            exit,
            delay: part.delay as f32,
        }
    }
}

fn canonical(c: &Canonical, exact: Anim) -> (Anim, Anim) {
    if c.keeps_site_curve {
        return (exact, exact);
    }
    let enter = anim(c.enter);
    (enter, c.exit.map(anim).unwrap_or(enter))
}

/// A theme curve as a Rune animation.
pub fn anim(c: theme::Curve) -> Anim {
    Anim::new(curve(c))
}

fn curve(c: theme::Curve) -> Curve {
    match c {
        theme::Curve::Spring(s) => Curve::Spring(spring(s)),
        theme::Curve::Tween(t) => Curve::tween(t.duration as f32, easing(t.easing)),
        // A keyframe track's overall timing; the keyframe values belong to the view.
        theme::Curve::Keyframes(k) => Curve::tween(k.duration as f32, easing(k.easing)),
        theme::Curve::Instant
        | theme::Curve::Static
        | theme::Curve::Native
        | theme::Curve::Behaviour => Curve::Instant,
    }
}

/// A theme spring as Rune's `Spring::new(duration, bounce)`; the conversion is exact.
pub fn spring(s: theme::SpringSpec) -> Spring {
    let r = s.rune();
    Spring::new(r.duration as f32, r.bounce as f32)
}

fn easing(e: theme::Easing) -> Easing {
    match e {
        theme::Easing::Linear => Easing::Linear,
        theme::Easing::CubicBezier(x1, y1, x2, y2) => {
            Easing::cubic(x1 as f32, y1 as f32, x2 as f32, y2 as f32)
        }
    }
}

/// Any animation as a spring, for APIs that take one (`El::motion`): see
/// [`PartMotion::enter_spring`].
pub fn as_spring_of(a: Anim) -> Spring {
    as_spring(a.curve)
}

fn as_spring(c: Curve) -> Spring {
    match c {
        Curve::Spring(s) => s,
        Curve::Instant => Spring::NONE,
        other => {
            let d = logical_duration(other);
            if d > 0.0 {
                Spring::new(d, 0.0)
            } else {
                Spring::NONE
            }
        }
    }
}

fn logical_duration(c: Curve) -> f32 {
    c.logical_duration()
}

/// A curve as a duration and an easing a sequence beat can carry: a spring becomes its sampled
/// response as CSS `linear()` stops (leaked: callers cache per motion set).
pub fn bake(anim: Anim) -> (f32, rune::Easing) {
    use rune::{Curve, Easing};
    match anim.curve {
        Curve::Tween { duration, easing } => (duration, easing),
        Curve::Spring(spring) => {
            const STOPS: usize = 32;
            let d = spring.settling_duration(0.001).max(0.01);
            let stops: Vec<[f32; 2]> = (0..=STOPS)
                .map(|i| {
                    let x = i as f32 / STOPS as f32;
                    [x, spring.sample(0.0, 0.0, 1.0, x * d).0]
                })
                .collect();
            (d, Easing::Piecewise(Box::leak(stops.into_boxed_slice())))
        }
        _ => (0.001, Easing::Linear),
    }
}

/// A pop played as keyframes, for badges that grow from smaller than Rune's transitions allow:
/// opacity 0 → 1, scale `from.0` → 1 and rotate `from.1`° → 0 on `anim` (a spring's overshoot
/// baked into the easing). Cached per site and motion set.
pub fn pop_beats(
    site: &'static str,
    motion: Motion,
    anim: Anim,
    from: (f32, f32),
) -> &'static [rune::Beat] {
    use std::collections::HashMap;
    use std::sync::{Mutex, OnceLock};
    type Cache = Mutex<HashMap<(&'static str, u8), &'static [rune::Beat]>>;
    static CACHE: OnceLock<Cache> = OnceLock::new();
    let mut map = CACHE
        .get_or_init(Default::default)
        .lock()
        .unwrap_or_else(|e| e.into_inner());
    let key = (site, motion.set as u8 | u8::from(motion.reduce) << 4);
    map.entry(key).or_insert_with(|| {
        let (d, easing) = bake(anim);
        // Reduce Motion keeps the fade and drops the transform.
        let from = if motion.reduce { (1.0, 0.0) } else { from };
        Box::leak(Box::new([
            rune::Beat::new(0.0)
                .opacity(0.0)
                .scale(from.0.max(0.001))
                .rotate(from.1.to_radians()),
            rune::Beat::new(f64::from(d)).easing(easing),
        ]))
    })
}

/// A rise played as keyframes: opacity 0 → 1 and y `dy` → 0 on `anim`. For elements a commit
/// Rune makes instant mounts (typing), since a one-shot sequence plays on mount whatever the
/// commit. Cached per site and motion set.
pub fn rise_beats(
    site: &'static str,
    motion: Motion,
    anim: Anim,
    dy: f32,
) -> &'static [rune::Beat] {
    use std::collections::HashMap;
    use std::sync::{Mutex, OnceLock};
    type Cache = Mutex<HashMap<(&'static str, u8), &'static [rune::Beat]>>;
    static CACHE: OnceLock<Cache> = OnceLock::new();
    let mut map = CACHE
        .get_or_init(Default::default)
        .lock()
        .unwrap_or_else(|e| e.into_inner());
    let key = (site, motion.set as u8 | u8::from(motion.reduce) << 4);
    map.entry(key).or_insert_with(|| {
        let (d, easing) = bake(anim);
        let dy = if motion.reduce { 0.0 } else { dy };
        Box::leak(Box::new([
            rune::Beat::new(0.0).opacity(0.0).translate(0.0, dy),
            rune::Beat::new(f64::from(d)).easing(easing),
        ]))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exact_takes_the_site_preset_and_canonical_its_proposal() {
        let exact = Motion::new(MotionSet::Exact, false);
        let canon = Motion::new(MotionSet::Canonical, false);
        // SUM-15, the selection cursor: SEL 1100/60/0.5 either way (CURSOR keeps it).
        let sel = exact.part("SUM-15", 0).enter_spring();
        assert!((sel.duration - 0.134).abs() < 0.001, "{sel:?}");
        assert!((sel.bounce + 0.218).abs() < 0.001, "{sel:?}");
        assert_eq!(canon.part("SUM-15", 0).enter_spring(), sel);
        // SUM-10, the scope pill: 560/36 exactly, PILL Spring::new(0.28, 0.2) canonically.
        let pill = canon.part("SUM-10", 0).enter_spring();
        assert_eq!(pill, Spring::new(0.28, 0.2));
        assert_ne!(exact.part("SUM-10", 0).enter_spring(), pill);
        // SUM-24's flash waits for the hints' exit: 0.3 s exactly.
        assert!((exact.part("SUM-24", 1).delay - 0.3).abs() < 1e-6);
    }

    #[test]
    fn canonical_exits_are_shorter_and_tweens_keep_their_duration() {
        let canon = Motion::new(MotionSet::Canonical, false);
        let flash = canon.part("SUM-24", 1);
        assert!(flash.exit_duration() < logical_duration(flash.enter.curve));
        let open = canon.part("SUM-06", 0);
        assert!((logical_duration(open.enter.curve) - 0.13).abs() < 1e-6);
        assert!((open.enter_spring().duration - 0.13).abs() < 1e-6);
    }

    #[test]
    fn a_cause_is_taken_once_per_window() {
        let mut c = Cause::default();
        assert!(!c.take(Win::Tray));
        c.ask(Win::Tray);
        assert!(!c.take(Win::Main));
        assert!(c.take(Win::Tray));
        assert!(!c.take(Win::Tray));
        c.ask_all();
        assert!(c.take(Win::Main) && c.take(Win::Summon) && c.take(Win::Tray));
    }

    #[test]
    fn every_summon_site_resolves_in_both_sets() {
        for set in [MotionSet::Exact, MotionSet::Canonical] {
            let m = Motion::new(set, false);
            for site in theme::sites::all().filter(|s| s.id.starts_with("SUM-")) {
                for i in 0..site.parts.len() {
                    let p = m.part(site.id, i);
                    assert!(p.delay >= 0.0, "{} {i}", site.id);
                }
            }
        }
    }
}

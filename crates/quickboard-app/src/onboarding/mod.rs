//! Onboarding (M6), ported from v0.2.5's `src/components/Onboarding.tsx`: six beats over the
//! main window on first run (core's `onboarded` flag unset) and on Settings → Replay.
//!
//! 0. Welcome ("Get started")
//! 1. Save your first thing: core saves a text Item in Personal / Uncategorized, the stamp lands,
//!    and the flow moves on 720 ms later
//! 2. Summon: waits for the real Summon hotkey ("There it is")
//! 3. The Tray: waits for the real Tray, or "Show me instead" shows it
//! 4. A couple of quick switches: Accessibility, launch at login, clipboard history
//! 5. You're all set ("Open quickboard" sets the flag)
//!
//! Skip (beats 0–4) and finishing set `onboarded` in core. Every control is a button, so Tab,
//! Return and Space step through it as well as the pointer; each beat focuses its main button.

pub mod view;

use quickboard_core::{FlagsPatch, UNCATEGORIZED};
use quickboard_theme::motion::timers;
use quickboard_theme::onboarding::BEATS;
use rune::{TextEdit, Tx};

use crate::state::{AppState, Boot};

/// The first Item lands here, like v0.2.5 (new users have no Environments yet).
pub const FIRST_ENVIRONMENT: &str = "Personal";
/// The beat container's exit (ONB-09 `exit`: 0.34 s), which the next beat waits for.
pub const BEAT_EXIT: f64 = 0.34;

/// Beats, by index.
pub mod beat {
    pub const HELLO: usize = 0;
    pub const SAVE: usize = 1;
    pub const SUMMON: usize = 2;
    pub const TRAY: usize = 3;
    pub const SETUP: usize = 4;
    pub const FINISH: usize = 5;
}

/// The LoopingCard's examples after the person's own Item (ONB-38).
pub const LOOP_EXAMPLES: [(&str, &str); 4] = [
    ("Work email", "you@company.com"),
    ("Home address", "22 Maple Street, Apt 4"),
    ("Wi-Fi password", "sunflower-garden-92"),
    ("Standup link", "meet.google.com/abc-defg"),
];

/// A change shown a frame after the commit that made it: what that commit mounts at its from-pose
/// (instantly, as typing and hotkey commits are) moves to rest on the poll's animated commit.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Later {
    seen: Option<f64>,
}

impl Later {
    /// True on the first poll in a later frame than the one that armed it.
    fn ready(&mut self, now: f64, tx: &mut Tx) -> bool {
        match self.seen {
            None => {
                self.seen = Some(now);
                tx.wake_after(std::time::Duration::ZERO);
                false
            }
            Some(t) if now > t => {
                self.seen = None;
                true
            }
            Some(_) => {
                tx.wake_after(std::time::Duration::ZERO);
                false
            }
        }
    }
}

/// A squash-and-stretch played frame by frame (Rune's keyframe sequences scale uniformly).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Squash {
    /// ONB-17: the preview card as the stamp lands.
    Stamp,
    /// ONB-24: the keycaps pressed by the real hotkey.
    Keys,
}

/// Where a running squash stands: `(scale x, scale y, y)`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SquashPose {
    pub kind: Squash,
    pub sx: f32,
    pub sy: f32,
    pub y: f32,
    start: Option<f64>,
}

impl SquashPose {
    fn new(kind: Squash) -> SquashPose {
        SquashPose {
            kind,
            sx: 1.0,
            sy: 1.0,
            y: 0.0,
            start: None,
        }
    }

    /// Step to `now`; false once it has finished (at rest).
    fn step(&mut self, now: f64) -> bool {
        let start = *self.start.get_or_insert(now);
        let t = (now - start) as f32;
        let (sx, sy, y, done) = squash_at(self.kind, t);
        (self.sx, self.sy, self.y) = (sx, sy, y);
        !done
    }
}

/// The squash keyframes at `t` seconds: `(sx, sy, y, finished)`.
///
/// - ONB-17: `scaleX [1, .98, 1.09, .98, 1]`, `scaleY [1, .98, .87, 1.04, 1]` at
///   `[0, .18, .38, .62, 1]` of 0.55 s, each segment `easeInOut`.
/// - ONB-24: `scaleY [1, .76, 1]`, `y [0, 5, 0]`, evenly over 0.42 s, each segment on the app's
///   ease-out.
pub fn squash_at(kind: Squash, t: f32) -> (f32, f32, f32, bool) {
    use quickboard_theme::motion::easing::{EASE_IN_OUT, EMIL_OUT};
    let (duration, times, xs, ys, dy, ease): (f32, &[f32], &[f32], &[f32], &[f32], _) = match kind {
        Squash::Stamp => (
            0.55,
            &[0.0, 0.18, 0.38, 0.62, 1.0],
            &[1.0, 0.98, 1.09, 0.98, 1.0],
            &[1.0, 0.98, 0.87, 1.04, 1.0],
            &[0.0; 5],
            EASE_IN_OUT,
        ),
        Squash::Keys => (
            0.42,
            &[0.0, 0.5, 1.0],
            &[1.0, 1.0, 1.0],
            &[1.0, 0.76, 1.0],
            &[0.0, 5.0, 0.0],
            EMIL_OUT,
        ),
    };
    let u = (t / duration).clamp(0.0, 1.0);
    if u >= 1.0 {
        return (1.0, 1.0, 0.0, true);
    }
    let i = times.windows(2).position(|w| u <= w[1]).unwrap_or(0);
    let local = (u - times[i]) / (times[i + 1] - times[i]);
    let quickboard_theme::motion::Easing::CubicBezier(a, b, c, d) = ease else {
        unreachable!()
    };
    let k = rune::Easing::cubic(a as f32, b as f32, c as f32, d as f32).eval(local);
    let lerp = |v: &[f32]| v[i] + (v[i + 1] - v[i]) * k;
    (lerp(xs), lerp(ys), lerp(dy), false)
}

/// Where the LoopingCard's typing loop stands.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LoopCard {
    /// Which example (wrapping).
    pub index: usize,
    /// Characters of the name and value shown.
    pub name_len: usize,
    pub value_len: usize,
    pub stamped: bool,
    pub clearing: bool,
    /// When the next step is due, on the poll clock.
    due: Option<f64>,
}

/// The flow's state.
pub struct Onboarding {
    pub beat: usize,
    /// Bumped on every show and beat change: keys that must remount (entrances replay).
    pub generation: u64,
    /// The next beat waits for the old one's exit (false for the first beat of a show).
    pub waits: bool,
    /// Closed this session (Skip or finish), whatever the flag says until core catches up.
    dismissed: bool,
    /// Settings → Replay: show even though `onboarded` is set.
    replaying: bool,
    pub name: TextEdit,
    pub value: TextEdit,
    /// The Item the Save beat made: (name, value), for the Summon beat and the LoopingCard.
    pub saved: Option<(String, String)>,
    /// The stamp is landing; the beat moves on at `advance_at`.
    pub stamping: bool,
    advance_at: Option<f64>,
    /// The real Summon / Tray showed during its beat.
    pub summoned: bool,
    pub tray_shown: bool,
    /// "Open quickboard" was pressed; the overlay leaves at `finish_at` (+280 ms).
    finish_at: Option<f64>,
    /// Accessibility is granted (polled every 2 s on the Setup beat).
    pub accessibility: bool,
    ax_due: Option<f64>,
    /// The focused Save field and the hovered control (ONB-12, ONB-14, ONB-30).
    pub focus: Option<&'static str>,
    pub hover: Option<String>,
    pub card: LoopCard,
    /// The beat's elements have mounted: from-poses switch to rest a frame later (the logo flip).
    pub entered: u64,
    enter_due: Option<f64>,
    /// Leaving (Skip, "Open quickboard"): the overlay blurs, grows and fades out until then
    /// (ONB-01), drawn though `onboarding_visible` is already false.
    leave_until: Option<f64>,
    /// The real Summon or Tray showed and the beat's reaction has mounted at its from-pose:
    /// it moves to rest on the next poll (the hotkey's commit lands at once).
    pub reacted: bool,
    react: Later,
    /// The Save beat's preview shows (ONB-15): follows "a field has text" a frame later, so
    /// the flip-up plays though typing commits land at once.
    pub preview_shown: bool,
    preview: Later,
    /// The focused field as drawn (ONB-14): follows `focus` a frame later, for the same reason.
    pub focus_shown: Option<&'static str>,
    focus_later: Later,
    /// A squash playing frame by frame (ONB-17, ONB-24).
    pub squash: Option<SquashPose>,
    /// The orb field's parallax offset (ONB-03), moved by the pointer without a commit.
    pub parallax: rune::Live<[f32; 2]>,
    /// The OnboardCard's tilt and sheen (ONB-16), likewise.
    pub tilt: CardTilt,
}

/// The OnboardCard's pointer-follow values (ONB-16): rotations in radians, the sheen's centre in
/// the card's points. Only one card shows at a time.
#[derive(Clone, Debug)]
pub struct CardTilt {
    pub rx: rune::Live<f32>,
    pub ry: rune::Live<f32>,
    pub sheen: rune::Live<[f32; 2]>,
}

impl Default for CardTilt {
    fn default() -> Self {
        CardTilt {
            rx: rune::Live::new(0.0),
            ry: rune::Live::new(0.0),
            sheen: rune::Live::new(view::SHEEN_REST),
        }
    }
}

impl Default for Onboarding {
    fn default() -> Self {
        Onboarding {
            beat: 0,
            generation: 0,
            waits: false,
            dismissed: false,
            replaying: false,
            name: TextEdit::new(""),
            value: TextEdit::new(""),
            saved: None,
            stamping: false,
            advance_at: None,
            summoned: false,
            tray_shown: false,
            finish_at: None,
            accessibility: false,
            ax_due: None,
            focus: None,
            hover: None,
            card: LoopCard::default(),
            entered: u64::MAX,
            enter_due: None,
            leave_until: None,
            reacted: false,
            react: Later::default(),
            preview_shown: false,
            preview: Later::default(),
            focus_shown: None,
            focus_later: Later::default(),
            squash: None,
            parallax: rune::Live::new([0.0, 0.0]),
            tilt: CardTilt::default(),
        }
    }
}

impl Onboarding {
    /// The real Summon panel showed (`summon:open`). True when the beat reacts.
    pub fn saw_summon(&mut self) -> bool {
        let reacts = self.beat == beat::SUMMON && !self.summoned;
        self.summoned |= reacts;
        reacts
    }

    /// The real Tray showed (`tray:open`). True when the beat reacts.
    pub fn saw_tray(&mut self) -> bool {
        let reacts = self.beat == beat::TRAY && !self.tray_shown;
        self.tray_shown |= reacts;
        reacts
    }

    /// The examples the LoopingCard types: the saved Item first, if it has a name.
    pub fn loop_items(&self) -> Vec<(String, String)> {
        let mut items: Vec<(String, String)> = Vec::new();
        if let Some((n, v)) = &self.saved {
            if !n.is_empty() {
                items.push((n.clone(), v.clone()));
            }
        }
        items.extend(
            LOOP_EXAMPLES
                .iter()
                .map(|(n, v)| (n.to_string(), v.to_string())),
        );
        items
    }

    fn enter_beat(&mut self, beat: usize, now: f64, waits: bool) {
        self.beat = beat;
        self.generation += 1;
        self.waits = waits;
        self.stamping = false;
        self.advance_at = None;
        self.summoned = false;
        self.tray_shown = false;
        self.reacted = false;
        self.react = Later::default();
        self.preview_shown = false;
        self.preview = Later::default();
        self.squash = None;
        self.hover = None;
        self.focus = None;
        if beat == self::beat::SAVE {
            self.name = TextEdit::new("");
            self.value = TextEdit::new("");
            self.name.focused = true;
        }
        if beat == self::beat::FINISH {
            self.card = LoopCard::default();
            self.card.due = Some(now + if waits { BEAT_EXIT } else { 0.0 });
        }
        self.ax_due = (beat == self::beat::SETUP).then_some(now);
        self.enter_due = Some(now + if waits { BEAT_EXIT } else { 0.0 } + 0.02);
    }
}

/// The label a saved Item gets: its name, else the value's first line (48 characters), else
/// "My first note".
pub fn first_label(name: &str, value: &str) -> String {
    let name = name.trim();
    if !name.is_empty() {
        return name.to_owned();
    }
    let line: String = value
        .trim()
        .split('\n')
        .next()
        .unwrap_or("")
        .chars()
        .take(48)
        .collect();
    if line.is_empty() {
        "My first note".into()
    } else {
        line
    }
}

/// The key of each beat's main control, focused when the beat starts.
pub fn primary_key(beat: usize, summoned: bool) -> &'static str {
    match beat {
        beat::HELLO => "onb-get-started",
        beat::SAVE => view::NAME_KEY,
        beat::SUMMON | beat::TRAY if summoned => "onb-got-it",
        beat::SUMMON => "onb-skip-for-now",
        beat::TRAY => "onb-show-me",
        beat::SETUP => "onb-continue",
        _ => "onb-open",
    }
}

impl AppState {
    /// Whether onboarding is drawn: running, or playing its exit (ONB-01).
    pub fn onboarding_drawn(&self) -> bool {
        self.onboarding_visible() || self.onboarding.leave_until.is_some()
    }

    /// Whether onboarding covers the main window now.
    pub fn onboarding_visible(&self) -> bool {
        self.boot == Boot::Ready
            && !self.onboarding.dismissed
            && (self.onboarding.replaying || !self.board.flags.onboarded)
    }

    /// Settings → About → Replay: from the first beat, with the saved Item forgotten. The flag
    /// stays set; a pass through Save adds another Item, as in v0.2.5.
    pub fn onboarding_replay(&mut self, tx: &mut Tx) {
        let generation = self.onboarding.generation;
        self.onboarding = Onboarding {
            generation,
            replaying: true,
            ..Onboarding::default()
        };
        self.onboarding.enter_beat(beat::HELLO, tx.clock(), false);
        tx.focus(primary_key(beat::HELLO, false), false);
        tx.request_poll();
    }

    /// Next (`d = 1`) or Back (`d = -1`).
    pub fn onboarding_go(&mut self, d: isize, tx: &mut Tx) {
        let next = (self.onboarding.beat as isize + d).clamp(0, BEATS as isize - 1) as usize;
        if next == self.onboarding.beat {
            return;
        }
        self.onboarding.enter_beat(next, tx.clock(), true);
        if next == beat::FINISH {
            // ONB-37: the Finish volley, timed from the beat's mount (after the old beat's exit).
            let reduced = self.motion().reduce;
            for ((x, y), at) in [(0.5, 0.42), (0.3, 0.5), (0.7, 0.5)]
                .into_iter()
                .zip(timers::ONB_FINISH_CONFETTI)
            {
                self.confetti
                    .fire_at_fraction(x, y, BEAT_EXIT + at, reduced, tx);
            }
        }
        if next == beat::SETUP && self.launch_at_login.is_none() {
            self.read_launch_at_login();
        }
        tx.focus(primary_key(next, false), false);
        tx.request_poll();
    }

    /// Skip, and the end of "Open quickboard": set `onboarded` in core and leave.
    pub fn onboarding_finish(&mut self, now: f64) {
        if self.onboarding_visible() {
            let exit = self.motion().part("ONB-01", 0).exit_duration();
            self.onboarding.leave_until = Some(now + f64::from(exit));
        }
        self.onboarding.dismissed = true;
        self.onboarding.replaying = false;
        self.onboarding.finish_at = None;
        self.board.flags.onboarded = true;
        let Some(core) = self.core.clone() else {
            return;
        };
        let handle = self.handle.clone();
        let _ = rune::task::spawn("quickboard-onboarded", move || {
            if let Err(e) = core.update_flags(FlagsPatch {
                onboarded: Some(true),
                ..FlagsPatch::default()
            }) {
                handle.update(move |s, _| s.status = Some(format!("Couldn't save: {e}")));
            }
        });
    }

    /// "Open quickboard": the overlay leaves 280 ms later (ONB-41).
    pub fn onboarding_open(&mut self, tx: &mut Tx) {
        if self.onboarding.finish_at.is_some() {
            return;
        }
        let due = tx.clock() + timers::ONB_OPEN_EXIT;
        self.onboarding.finish_at = Some(due);
        tx.wake_at(due);
        // ONB-41: one burst under the button, then the overlay leaves.
        let reduced = self.motion().reduce;
        self.confetti.fire_at_fraction(0.5, 0.72, 0.0, reduced, tx);
    }

    /// "Save it", or Return in either field: needs a value. Core saves the Item; the stamp
    /// lands; the flow moves on 720 ms later (ONB-22).
    pub fn onboarding_save(&mut self, tx: &mut Tx) {
        let o = &self.onboarding;
        let value = o.value.text.trim().to_owned();
        if value.is_empty() || o.stamping {
            return;
        }
        let label = first_label(&o.name.text, &value);
        self.onboarding.stamping = true;
        self.onboarding.squash = Some(SquashPose::new(Squash::Stamp));
        tx.request_poll();
        self.onboarding.saved = Some((label.clone(), value.clone()));
        let due = tx.clock() + timers::ONB_SAVE_ADVANCE;
        self.onboarding.advance_at = Some(due);
        tx.wake_at(due);
        let Some(core) = self.core.clone() else {
            return;
        };
        let handle = self.handle.clone();
        let _ = rune::task::spawn("quickboard-first-item", move || {
            // Best-effort like v0.2.5; a failure only shows in the status line.
            if let Err(e) =
                core.add_text_item(&label, UNCATEGORIZED, FIRST_ENVIRONMENT, false, &value)
            {
                handle.update(move |s, _| s.status = Some(format!("Couldn't save: {e}")));
            }
        });
    }

    /// "Show me instead": the real Tray.
    pub fn onboarding_show_tray(&mut self) {
        if !self.tray_open {
            self.show_tray(None);
        } else {
            self.onboarding.saw_tray();
        }
    }

    /// "Enable": System Settings → Privacy & Security → Accessibility.
    pub fn onboarding_enable_accessibility(&mut self) {
        let _ = rune::privacy::open_privacy_settings(rune::privacy::Permission::Accessibility);
    }

    /// Onboarding's timers: the Save beat's advance, "Open quickboard", the Accessibility poll,
    /// the LoopingCard, and the frame after a beat mounts. True when something changed.
    pub fn onboarding_poll(&mut self, now: f64, tx: &mut Tx) -> bool {
        let changed = self.onboarding_steps(now, tx);
        if changed {
            // Every step here comes from a timer, a hotkey or a typed character, none of them
            // input Rune animates: the beat changes, the logo flip, the reactions, the
            // LoopingCard, the Accessibility badge and the exit all need the motion asked for.
            tx.animated();
        }
        changed
    }

    fn onboarding_steps(&mut self, now: f64, tx: &mut Tx) -> bool {
        if let Some(until) = self.onboarding.leave_until {
            if now >= until {
                self.onboarding.leave_until = None;
                return true;
            }
            tx.wake_at(until);
        }
        if !self.onboarding_visible() {
            return false;
        }
        let mut changed = false;
        if self.onboarding.generation == 0 {
            // First show of this run (a fresh folder): start at the first beat.
            self.onboarding.enter_beat(beat::HELLO, now, false);
            tx.focus(primary_key(beat::HELLO, false), false);
            changed = true;
        }
        if self.onboarding.enter_due.is_some_and(|d| now >= d) {
            self.onboarding.enter_due = None;
            self.onboarding.entered = self.onboarding.generation;
            changed = true;
        } else if let Some(d) = self.onboarding.enter_due {
            tx.wake_at(d);
        }
        if let Some(due) = self.onboarding.advance_at {
            if now >= due {
                self.onboarding.advance_at = None;
                self.onboarding.enter_beat(beat::SUMMON, now, true);
                tx.focus(primary_key(beat::SUMMON, false), false);
                changed = true;
            } else {
                tx.wake_at(due);
            }
        }
        if let Some(due) = self.onboarding.finish_at {
            if now >= due {
                self.onboarding_finish(now);
                return true;
            }
            tx.wake_at(due);
        }
        if let Some(due) = self.onboarding.ax_due {
            if now >= due {
                let granted =
                    rune::privacy::status(rune::privacy::Permission::Accessibility).is_granted();
                changed |= granted != self.onboarding.accessibility;
                self.onboarding.accessibility = granted;
                let next = now + timers::ACCESSIBILITY_POLL_ONBOARDING;
                self.onboarding.ax_due = Some(next);
                tx.wake_at(next);
            } else {
                tx.wake_at(due);
            }
        }
        if self.onboarding.beat == beat::FINISH {
            changed |= self.loop_step(now, tx);
        }
        changed |= self.onboarding_reveals(now, tx);
        changed
    }

    /// The frame-late reveals and the frame-by-frame squash.
    fn onboarding_reveals(&mut self, now: f64, tx: &mut Tx) -> bool {
        let o = &mut self.onboarding;
        let mut changed = false;
        let hit = (o.beat == beat::SUMMON && o.summoned) || (o.beat == beat::TRAY && o.tray_shown);
        if hit && !o.reacted {
            if o.squash.is_none() && !self.board.settings.reduce_motion {
                o.squash = Some(SquashPose::new(Squash::Keys));
            }
            if o.react.ready(now, tx) {
                o.reacted = true;
                changed = true;
            }
        }
        let has = o.beat == beat::SAVE
            && (!o.name.text.trim().is_empty() || !o.value.text.trim().is_empty());
        if has != o.preview_shown && !o.stamping && o.preview.ready(now, tx) {
            o.preview_shown = has;
            changed = true;
        }
        if o.focus != o.focus_shown && o.focus_later.ready(now, tx) {
            o.focus_shown = o.focus;
            changed = true;
        }
        if let Some(sq) = &mut o.squash {
            if !sq.step(now) {
                o.squash = None;
            }
            tx.wake_after(std::time::Duration::ZERO);
            changed = true;
        }
        changed
    }

    /// Advance the LoopingCard: type the name (45 ms a character), pause 180 ms, type the value
    /// (36 ms), wait 330 ms, stamp, hold 1150 ms, blur out 340 ms, clear, 120 ms, next.
    fn loop_step(&mut self, now: f64, tx: &mut Tx) -> bool {
        let items = self.onboarding.loop_items();
        let reduced = self.board.settings.reduce_motion;
        let c = &mut self.onboarding.card;
        if reduced {
            // Static: the first example typed and stamped.
            let (n, v) = &items[0];
            let rest = LoopCard {
                index: 0,
                name_len: n.chars().count(),
                value_len: v.chars().count(),
                stamped: true,
                clearing: false,
                due: None,
            };
            let changed = *c != rest;
            *c = rest;
            return changed;
        }
        let mut changed = false;
        // Catch up at most a handful of steps per frame (a long stall jumps ahead cleanly).
        for _ in 0..8 {
            let Some(due) = c.due else {
                return changed;
            };
            if now < due {
                tx.wake_at(due);
                return changed;
            }
            let (n, v) = &items[c.index % items.len()];
            let (nl, vl) = (n.chars().count(), v.chars().count());
            let next = if c.clearing {
                // Cleared: on to the next example.
                c.clearing = false;
                c.stamped = false;
                c.name_len = 0;
                c.value_len = 0;
                c.index += 1;
                timers::LOOP_NEXT
            } else if c.stamped {
                c.clearing = true;
                timers::LOOP_CLEAR
            } else if c.name_len < nl {
                c.name_len += 1;
                if c.name_len == nl {
                    timers::LOOP_AFTER_NAME
                } else {
                    timers::LOOP_NAME_CHAR
                }
            } else if c.value_len < vl {
                c.value_len += 1;
                if c.value_len == vl {
                    timers::LOOP_BEFORE_STAMP
                } else {
                    timers::LOOP_VALUE_CHAR
                }
            } else {
                c.stamped = true;
                timers::LOOP_HOLD
            };
            c.due = Some(due + next);
            changed = true;
        }
        if let Some(due) = c.due {
            tx.wake_at(due);
        }
        changed
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn labels_fall_back_like_v025() {
        assert_eq!(first_label(" Work email ", "x"), "Work email");
        assert_eq!(first_label("", "line one\nline two"), "line one");
        assert_eq!(first_label("", &"y".repeat(60)).chars().count(), 48);
        assert_eq!(first_label("  ", "  "), "My first note");
    }

    #[test]
    fn the_loop_puts_the_saved_item_first() {
        let mut o = Onboarding::default();
        assert_eq!(o.loop_items().len(), 4);
        o.saved = Some(("Work email".into(), "sam@example.com".into()));
        let items = o.loop_items();
        assert_eq!(items.len(), 5);
        assert_eq!(items[0].1, "sam@example.com");
    }
}

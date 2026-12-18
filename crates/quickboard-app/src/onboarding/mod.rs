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
    /// Where the pointer is, for the orb field's parallax (ONB-03), as (−0.5…0.5) of the window.
    pub pointer: (f32, f32),
    pub card: LoopCard,
    /// The beat's elements have mounted: from-poses switch to rest a frame later (the logo flip).
    pub entered: u64,
    enter_due: Option<f64>,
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
            pointer: (0.0, 0.0),
            card: LoopCard::default(),
            entered: u64::MAX,
            enter_due: None,
        }
    }
}

impl Onboarding {
    /// The real Summon panel showed (`summon:open`).
    pub fn saw_summon(&mut self) {
        if self.beat == beat::SUMMON {
            self.summoned = true;
        }
    }

    /// The real Tray showed (`tray:open`).
    pub fn saw_tray(&mut self) {
        if self.beat == beat::TRAY {
            self.tray_shown = true;
        }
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
        if next == beat::SETUP && self.launch_at_login.is_none() {
            self.read_launch_at_login();
        }
        tx.focus(primary_key(next, false), false);
        tx.request_poll();
    }

    /// Skip, and the end of "Open quickboard": set `onboarded` in core and leave.
    pub fn onboarding_finish(&mut self) {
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
                self.onboarding_finish();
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

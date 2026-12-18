//! Timeouts that sequence UI, in seconds, with the catalog ids that use them.

/// Toasts auto-dismiss (GLB-03); at most [`TOAST_MAX`] stack.
pub const TOAST_DISMISS: f64 = 2.2;
pub const TOAST_MAX: usize = 3;
/// Copy feedback reverts (SUM-44, `COPY_REVERT_MS`).
pub const COPY_REVERT: f64 = 1.2;
/// Summon flash stays up (SUM-26).
pub const SUMMON_FLASH: f64 = 1.5;
/// Paste-at-cursor key-window settle floor, and the activation poll (SUM-04).
pub const PASTE_SETTLE_MIN: f64 = 0.14;
pub const PASTE_ACTIVATION_POLL_MAX: f64 = 0.4;
pub const PASTE_ACTIVATION_POLL_STEP: f64 = 0.02;
/// Tray window hides this long after its exit starts (TRY-08).
pub const TRAY_HIDE_DELAY: f64 = 0.18;
/// Tray notice toast (TRY-13).
pub const TRAY_NOTICE: f64 = 3.2;
/// Tray paste flash id clears (TRY-36).
pub const TRAY_FLASH_CLEAR: f64 = 0.95;
/// Commit sheet closes after its done state (CMT-09).
pub const COMMIT_CLOSE: f64 = 0.52;
/// New-row mint highlight clears (GLB-08; the animation is 1.15 s).
pub const MINT_CLEAR: f64 = 1.5;
/// Confetti nodes are removed (GLB-06; the animation is 1.15 s).
pub const CONFETTI_CLEANUP: f64 = 1.3;
/// Milestone celebration's third burst (GLB-07).
pub const MILESTONE_THIRD_BURST: f64 = 0.18;
/// New item sheet closes after "Added to board" (SHT-30).
pub const NEW_ITEM_CLOSE: f64 = 0.48;
/// Backup button returns to idle (SET-06).
pub const BACKUP_DONE_TO_IDLE: f64 = 2.6;
/// Default confidential auto-hide (SUM-45, settings `autoHideSeconds`).
pub const REVEAL_AUTO_HIDE_DEFAULT: f64 = 15.0;
pub const REVEAL_AUTO_HIDE_OPTIONS: [f64; 4] = [15.0, 30.0, 60.0, 300.0];
/// Accessibility polling: board banner (BRD-02) and onboarding (ONB-32).
pub const ACCESSIBILITY_POLL_BOARD: f64 = 2.5;
pub const ACCESSIBILITY_POLL_ONBOARDING: f64 = 2.0;
/// Drag-out: safety timeout if no drag end arrives, and how long the
/// "dragging out" flag outlives the drag (SUM-31, TRY-65, BRD-56).
pub const DRAG_SAFETY: f64 = 15.0;
pub const DRAG_FLAG_TAIL: f64 = 0.12;
/// Onboarding: Save beat advance (ONB-22), finish confetti (ONB-37),
/// "Open quickboard" exit (ONB-41).
pub const ONB_SAVE_ADVANCE: f64 = 0.72;
pub const ONB_FINISH_CONFETTI: [f64; 3] = [0.24, 0.48, 0.62];
pub const ONB_OPEN_EXIT: f64 = 0.28;
/// Onboarding LoopingCard (ONB-38): per character of the name and value,
/// then the pauses between phases.
pub const LOOP_NAME_CHAR: f64 = 0.045;
pub const LOOP_AFTER_NAME: f64 = 0.18;
pub const LOOP_VALUE_CHAR: f64 = 0.036;
pub const LOOP_BEFORE_STAMP: f64 = 0.33;
pub const LOOP_HOLD: f64 = 1.15;
pub const LOOP_CLEAR: f64 = 0.34;
pub const LOOP_NEXT: f64 = 0.12;
/// Welcome confetti (dead WelcomeOverlay, ONB-44).
pub const WELCOME_CONFETTI: [f64; 3] = [0.65, 0.88, 1.04];
/// Clipboard → Tray cross-window sync debounce (TRY Surprise 14).
pub const CLIP_SYNC_DEBOUNCE: f64 = 0.25;
/// Tooltip delays (Radix defaults, UI-02).
pub const TOOLTIP_DELAY: f64 = 0.7;
pub const TOOLTIP_SKIP_DELAY: f64 = 0.3;
/// slot-text: stagger per character (SET-02, BRD-22).
pub const SLOT_STAGGER: f64 = 0.045;
/// Shader cover bake: frames waited before the first and each capture (GLB-09).
pub const BAKE_WARMUP_FRAMES: u32 = 3;
pub const BAKE_FRAMES_PER_JOB: u32 = 11;

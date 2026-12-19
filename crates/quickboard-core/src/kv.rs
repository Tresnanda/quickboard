//! Settings, profile and onboarding flags: typed records stored encrypted in
//! the `kv` table (one row per key, the value sealed to `kv:<key>`).
//!
//! The JSON shape (camelCase) is the one the webview kept in localStorage, so
//! the legacy import maps it directly and the UI keeps its field names.

use rusqlite::{params, Connection, OptionalExtension};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::crypto::field;
use crate::fsutil::now_ms;
use crate::seal::{owner, Sealer};
use crate::store::{sql, Store};

pub(crate) const SETTINGS: &str = "settings";
pub(crate) const PROFILE: &str = "profile";
pub(crate) const FLAGS: &str = "flags";
/// The last "Pasted image N" number handed out.
pub(crate) const IMAGE_SEQ: &str = "clip_image_seq";

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Density {
    Comfortable,
    Compact,
}

/// App preferences.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
    pub confirm_delete: bool,
    /// The Environment the board opens on, by name; `None` remembers the last
    /// one (or All).
    pub default_environment: Option<String>,
    pub reduce_motion: bool,
    pub density: Density,
    /// Revealed secrets hide again after this many seconds.
    pub auto_hide_seconds: i64,
    /// Hide revealed secrets when the window loses focus.
    pub lock_on_blur: bool,
    pub sound_effects: bool,
    /// Opt-in: record copies into the Tray's Clipboard lane.
    pub clipboard_history: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            confirm_delete: true,
            default_environment: None,
            reduce_motion: false,
            density: Density::Comfortable,
            auto_hide_seconds: 15,
            lock_on_blur: true,
            sound_effects: true,
            clipboard_history: false,
        }
    }
}

/// A change to some settings; absent fields stay as they are.
#[derive(Deserialize, Clone, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub struct SettingsPatch {
    pub confirm_delete: Option<bool>,
    #[serde(default, deserialize_with = "crate::serde_util::double_option")]
    pub default_environment: Option<Option<String>>,
    pub reduce_motion: Option<bool>,
    pub density: Option<Density>,
    pub auto_hide_seconds: Option<i64>,
    pub lock_on_blur: Option<bool>,
    pub sound_effects: Option<bool>,
    pub clipboard_history: Option<bool>,
}

impl SettingsPatch {
    fn apply(self, s: &mut Settings) {
        macro_rules! set {
            ($($f:ident),*) => { $(if let Some(v) = self.$f { s.$f = v; })* };
        }
        set!(
            confirm_delete,
            default_environment,
            reduce_motion,
            density,
            auto_hide_seconds,
            lock_on_blur,
            sound_effects,
            clipboard_history
        );
    }
}

/// The local user's profile card.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase", default)]
pub struct Profile {
    pub name: String,
    pub tint: String,
    /// The avatar photo as a `data:` URL (cropped in the UI).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub photo: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    /// The generated avatar's style; `None` is Silk. A photo wins over it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cover_style: Option<crate::covers::CoverStyle>,
}

impl Default for Profile {
    fn default() -> Self {
        Profile {
            name: "you".into(),
            tint: "violet".into(),
            photo: None,
            status: None,
            cover_style: None,
        }
    }
}

#[derive(Deserialize, Clone, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub struct ProfilePatch {
    pub name: Option<String>,
    pub tint: Option<String>,
    #[serde(default, deserialize_with = "crate::serde_util::double_option")]
    pub photo: Option<Option<String>>,
    #[serde(default, deserialize_with = "crate::serde_util::double_option")]
    pub status: Option<Option<String>>,
    #[serde(default, deserialize_with = "crate::serde_util::double_option")]
    pub cover_style: Option<Option<crate::covers::CoverStyle>>,
}

impl ProfilePatch {
    fn apply(self, p: &mut Profile) {
        macro_rules! set {
            ($($f:ident),*) => { $(if let Some(v) = self.$f { p.$f = v; })* };
        }
        set!(name, tint, photo, status, cover_style);
    }
}

/// One-time flags (onboarding seen, welcome seen, Tray button discovered,
/// recovery-key nudge dismissed, the Rune app's v1.0.0 cutover from the
/// Tauri app done). A field added later reads as `false` from older rows
/// (`serde(default)`), so a new flag needs no migration.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "camelCase", default)]
pub struct Flags {
    pub onboarded: bool,
    pub welcomed: bool,
    pub tray_seen: bool,
    pub recovery_nudged: bool,
    /// The production Rune app (v1.0.0) moved the Tauri app's login item
    /// and swept its WebKit leftovers. Set once, never by the Tauri app.
    pub tauri_cutover: bool,
}

#[derive(Deserialize, Clone, Copy, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub struct FlagsPatch {
    pub onboarded: Option<bool>,
    pub welcomed: Option<bool>,
    pub tray_seen: Option<bool>,
    pub recovery_nudged: Option<bool>,
    pub tauri_cutover: Option<bool>,
}

impl FlagsPatch {
    fn apply(self, f: &mut Flags) {
        macro_rules! set {
            ($($f:ident),*) => { $(if let Some(v) = self.$f { f.$f = v; })* };
        }
        set!(
            onboarded,
            welcomed,
            tray_seen,
            recovery_nudged,
            tauri_cutover
        );
    }
}

/// `T`'s defaults overlaid with every field of `legacy` that has the right
/// type; malformed fields are skipped, not fatal.
pub(crate) fn merge_lenient<T: Serialize + DeserializeOwned + Default>(legacy: &Value) -> T {
    let mut base = serde_json::to_value(T::default()).unwrap_or(Value::Null);
    if let (Some(obj), Some(_)) = (legacy.as_object(), base.as_object()) {
        for (k, v) in obj {
            let mut candidate = base.clone();
            candidate[k] = v.clone();
            // Known field of the right type: it survives a round trip.
            let known = serde_json::from_value::<T>(candidate)
                .ok()
                .and_then(|t| serde_json::to_value(t).ok())
                .is_some_and(|out| out.get(k) == Some(v));
            if known {
                base[k] = v.clone();
            }
        }
    }
    serde_json::from_value(base).unwrap_or_default()
}

pub(crate) fn get<T: DeserializeOwned + Default>(
    s: &Sealer,
    conn: &Connection,
    key: &str,
) -> Result<T, String> {
    let ct: Option<Vec<u8>> = conn
        .query_row("SELECT value FROM kv WHERE key=?1", [key], |r| r.get(0))
        .optional()
        .map_err(sql)?;
    match ct {
        None => Ok(T::default()),
        Some(ct) => s.open_json(&owner("kv", key), field::DATA, &ct),
    }
}

pub(crate) fn put<T: Serialize>(
    s: &Sealer,
    conn: &Connection,
    key: &str,
    v: &T,
) -> Result<(), String> {
    let ct = s.seal_json(&owner("kv", key), field::DATA, v)?;
    conn.execute(
        "INSERT INTO kv (key, value, updated_at) VALUES (?1, ?2, ?3) \
         ON CONFLICT(key) DO UPDATE SET value=excluded.value, updated_at=excluded.updated_at",
        params![key, ct, now_ms()],
    )
    .map_err(sql)?;
    Ok(())
}

/// Keep the default-Environment setting pointing at a renamed Environment
/// (or clear it when `new` is `None`, a deleted one).
pub(crate) fn rename_default_environment(
    store: &Store,
    conn: &Connection,
    old: &str,
    new: Option<&str>,
) -> Result<(), String> {
    let mut s: Settings = get(&store.s, conn, SETTINGS)?;
    if s.default_environment.as_deref() == Some(old) {
        s.default_environment = new.map(str::to_string);
        put(&store.s, conn, SETTINGS, &s)?;
    }
    Ok(())
}

impl Store {
    pub(crate) fn settings(&self) -> Result<Settings, String> {
        get(&self.s, &self.conn, SETTINGS)
    }

    pub(crate) fn update_settings(&self, patch: SettingsPatch) -> Result<Settings, String> {
        let tx = self.conn.unchecked_transaction().map_err(sql)?;
        let mut s: Settings = get(&self.s, &tx, SETTINGS)?;
        patch.apply(&mut s);
        put(&self.s, &tx, SETTINGS, &s)?;
        tx.commit().map_err(sql)?;
        Ok(s)
    }

    pub(crate) fn profile(&self) -> Result<Profile, String> {
        get(&self.s, &self.conn, PROFILE)
    }

    pub(crate) fn update_profile(&self, patch: ProfilePatch) -> Result<Profile, String> {
        let tx = self.conn.unchecked_transaction().map_err(sql)?;
        let mut p: Profile = get(&self.s, &tx, PROFILE)?;
        patch.apply(&mut p);
        put(&self.s, &tx, PROFILE, &p)?;
        tx.commit().map_err(sql)?;
        Ok(p)
    }

    pub(crate) fn flags(&self) -> Result<Flags, String> {
        get(&self.s, &self.conn, FLAGS)
    }

    pub(crate) fn update_flags(&self, patch: FlagsPatch) -> Result<Flags, String> {
        let tx = self.conn.unchecked_transaction().map_err(sql)?;
        let mut f: Flags = get(&self.s, &tx, FLAGS)?;
        patch.apply(&mut f);
        put(&self.s, &tx, FLAGS, &f)?;
        tx.commit().map_err(sql)?;
        Ok(f)
    }
}

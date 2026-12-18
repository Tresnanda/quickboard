//! Text backups: export the board's text to a JSON file, import it back.
//!
//! A backup is text-only and honest about it: only non-confidential text
//! Items carry a `value`. Files and Confidential items are written as
//! metadata with a null value and counted under `excluded`; they can't be
//! restored from here. `version` is the format hook: a reader refuses
//! versions it doesn't know rather than import a mismatched shape. The file
//! shape is the v0.2.x one (`created_at` in seconds).

use std::collections::HashSet;
use std::path::Path;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::events::Change;
use crate::fsutil::{self, now_ms};
use crate::model::Kind;
use crate::store::sql;
use crate::Core;

pub const BACKUP_VERSION: i64 = 1;

/// One Item as written to the file.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct ExportedItem {
    pub label: String,
    pub kind: Kind,
    pub category: String,
    pub environment: String,
    pub confidential: bool,
    pub value: Option<String>,
    /// Seconds since the Unix epoch.
    pub created_at: i64,
}

#[derive(Serialize)]
struct Excluded {
    files: usize,
    confidential: usize,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Envelope<'a> {
    version: i64,
    exported_at: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    app_version: Option<&'a str>,
    includes: &'static str,
    excluded: Excluded,
    items: &'a [ExportedItem],
}

/// An entry that can be recreated: text with a value.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ImportableItem {
    pub label: String,
    pub category: String,
    pub environment: String,
    pub confidential: bool,
    pub value: String,
}

/// What a backup file holds, before importing it.
#[derive(Serialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct BackupPreview {
    pub importable: usize,
    /// Files, Confidential and malformed entries.
    pub skipped: usize,
}

/// What an import did.
#[derive(Serialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct BackupImport {
    pub imported: usize,
    /// Rows matching an existing Item (label, Category, Environment, kind).
    pub duplicates: usize,
    pub skipped: usize,
}

/// `ms` since the epoch as an ISO 8601 UTC timestamp with milliseconds.
pub(crate) fn iso8601(ms: i64) -> String {
    let secs = ms.div_euclid(1000);
    let millis = ms.rem_euclid(1000);
    let days = secs.div_euclid(86_400);
    let rem = secs.rem_euclid(86_400);
    // Civil-from-days (Howard Hinnant).
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    format!(
        "{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}.{millis:03}Z",
        rem / 3600,
        rem % 3600 / 60,
        rem % 60
    )
}

/// Serialize items into the versioned envelope (pretty JSON).
pub fn serialize_backup(items: &[ExportedItem], app_version: Option<&str>, now: i64) -> String {
    let env = Envelope {
        version: BACKUP_VERSION,
        exported_at: iso8601(now),
        app_version,
        includes: "text",
        excluded: Excluded {
            files: items.iter().filter(|i| i.kind == Kind::File).count(),
            confidential: items.iter().filter(|i| i.confidential).count(),
        },
        items,
    };
    serde_json::to_string_pretty(&env).unwrap_or_default()
}

/// Parse and validate a backup: the importable entries (text with a value)
/// and the count of everything else. Errors on malformed JSON or an unknown
/// version, with a message the UI shows as is.
pub fn parse_backup(json: &str) -> Result<(Vec<ImportableItem>, usize), String> {
    let parsed: Value = serde_json::from_str(json).map_err(|_| {
        "This file isn't valid JSON — it may be corrupted or not a quickboard backup.".to_string()
    })?;
    let obj = parsed
        .as_object()
        .ok_or("This doesn't look like a quickboard backup.")?;
    let version = obj.get("version").cloned().unwrap_or(Value::Null);
    if version.as_f64() != Some(BACKUP_VERSION as f64) {
        let shown = match &version {
            Value::Null => "undefined".to_string(),
            Value::String(s) => s.clone(),
            v => v.to_string(),
        };
        return Err(format!(
            "Unsupported backup version {shown} — this quickboard expects version {BACKUP_VERSION}."
        ));
    }
    let items = obj
        .get("items")
        .and_then(Value::as_array)
        .ok_or("This backup is missing its items list.")?;
    let mut importable = Vec::new();
    let mut skipped = 0;
    for raw in items {
        let Some(it) = raw.as_object() else {
            skipped += 1;
            continue;
        };
        let s = |k: &str| it.get(k).and_then(Value::as_str);
        let (Some(label), Some(kind), Some(category), Some(environment)) =
            (s("label"), s("kind"), s("category"), s("environment"))
        else {
            skipped += 1;
            continue;
        };
        if !it.contains_key("value") {
            skipped += 1;
            continue;
        }
        match (kind, s("value")) {
            ("Text", Some(value)) => importable.push(ImportableItem {
                label: label.to_string(),
                category: category.to_string(),
                environment: environment.to_string(),
                confidential: it
                    .get("confidential")
                    .and_then(Value::as_bool)
                    .unwrap_or(false),
                value: value.to_string(),
            }),
            _ => skipped += 1,
        }
    }
    Ok((importable, skipped))
}

impl Core {
    /// Write a text backup of the board to `path` (atomically). Returns how
    /// many Items carry their value.
    pub fn export_backup(&self, path: &Path, app_version: Option<&str>) -> Result<usize, String> {
        let json = {
            let store = self.store();
            let items = store
                .list()?
                .into_iter()
                .map(|it| {
                    let value = if it.kind == Kind::Text && !it.confidential {
                        store.get_text(&it.id).ok()
                    } else {
                        None
                    };
                    ExportedItem {
                        label: it.label,
                        kind: it.kind,
                        category: it.category,
                        environment: it.environment,
                        confidential: it.confidential,
                        value,
                        created_at: it.created_at.div_euclid(1000),
                    }
                })
                .collect::<Vec<_>>();
            let included = items.iter().filter(|i| i.value.is_some()).count();
            (serialize_backup(&items, app_version, now_ms()), included)
        };
        fsutil::atomic_write(path, json.0.as_bytes()).map_err(|e| e.to_string())?;
        Ok(json.1)
    }

    /// Read a backup file and say what an import would bring in.
    pub fn preview_backup(&self, path: &Path) -> Result<BackupPreview, String> {
        let json = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
        let (items, skipped) = parse_backup(&json)?;
        Ok(BackupPreview {
            importable: items.len(),
            skipped,
        })
    }

    /// Import a backup's text Items in one transaction, skipping any that
    /// match an existing Item (or an earlier row) on label, Category,
    /// Environment and kind.
    pub fn import_backup(&self, path: &Path) -> Result<BackupImport, String> {
        let json = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
        let (items, skipped) = parse_backup(&json)?;
        let mut ids = Vec::new();
        let mut duplicates = 0;
        {
            let store = self.store();
            let mut seen: HashSet<(String, String, String, bool)> = store
                .list()?
                .into_iter()
                .map(|i| (i.label, i.category, i.environment, i.kind == Kind::Text))
                .collect();
            let tx = store.conn.unchecked_transaction().map_err(sql)?;
            for row in &items {
                let key = (
                    row.label.clone(),
                    row.category.clone(),
                    row.environment.clone(),
                    true,
                );
                if seen.contains(&key) {
                    duplicates += 1;
                    continue;
                }
                ids.push(store.insert_text(
                    &tx,
                    &row.label,
                    &row.category,
                    &row.environment,
                    row.confidential,
                    &row.value,
                )?);
                seen.insert(key);
            }
            tx.commit().map_err(sql)?;
        }
        self.emit(Change::Items { ids: ids.clone() });
        self.emit(Change::Taxonomy);
        Ok(BackupImport {
            imported: ids.len(),
            duplicates,
            skipped,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(label: &str, kind: Kind, confidential: bool, value: Option<&str>) -> ExportedItem {
        ExportedItem {
            label: label.into(),
            kind,
            category: "Work".into(),
            environment: "prod".into(),
            confidential,
            value: value.map(str::to_string),
            created_at: 1000,
        }
    }

    #[test]
    fn the_envelope_counts_what_it_excludes() {
        let items = [
            item("API key", Kind::Text, false, Some("sk-abc123")),
            item("DB password", Kind::Text, true, None),
            item("cert.pem", Kind::File, false, None),
        ];
        let v: Value = serde_json::from_str(&serialize_backup(&items, None, 0)).unwrap();
        assert_eq!(v["version"], 1);
        assert_eq!(v["includes"], "text");
        assert_eq!(
            v["excluded"],
            serde_json::json!({"files": 1, "confidential": 1})
        );
        assert_eq!(v["items"].as_array().unwrap().len(), 3);
        assert_eq!(v["exportedAt"], "1970-01-01T00:00:00.000Z");
        assert!(v.get("appVersion").is_none());
        let v: Value = serde_json::from_str(&serialize_backup(&items, Some("0.2.4"), 0)).unwrap();
        assert_eq!(v["appVersion"], "0.2.4");
    }

    #[test]
    fn iso_dates_match_javascript() {
        assert_eq!(iso8601(1_765_000_000_123), "2025-12-06T05:46:40.123Z");
        assert_eq!(iso8601(951_782_400_000), "2000-02-29T00:00:00.000Z");
    }

    #[test]
    fn a_round_trip_keeps_only_text_with_values() {
        let items = [
            item("API key", Kind::Text, false, Some("sk-abc123")),
            item("DB password", Kind::Text, true, None),
            item("cert.pem", Kind::File, false, None),
        ];
        let (ok, skipped) = parse_backup(&serialize_backup(&items, None, 0)).unwrap();
        assert_eq!(skipped, 2);
        assert_eq!(
            ok,
            vec![ImportableItem {
                label: "API key".into(),
                category: "Work".into(),
                environment: "prod".into(),
                confidential: false,
                value: "sk-abc123".into(),
            }]
        );
    }

    #[test]
    fn bad_files_are_refused_with_the_ui_messages() {
        assert!(parse_backup("{nope")
            .unwrap_err()
            .contains("isn't valid JSON"));
        assert_eq!(
            parse_backup("[]").unwrap_err(),
            "This doesn't look like a quickboard backup."
        );
        assert_eq!(
            parse_backup(r#"{"version":2,"items":[]}"#).unwrap_err(),
            "Unsupported backup version 2 — this quickboard expects version 1."
        );
        assert!(parse_backup(r#"{"items":[]}"#)
            .unwrap_err()
            .contains("version undefined"));
        assert_eq!(
            parse_backup(r#"{"version":1}"#).unwrap_err(),
            "This backup is missing its items list."
        );
    }

    #[test]
    fn malformed_rows_are_skipped_and_confidential_defaults_to_false() {
        let json = r#"{"version":1,"items":[
            null, {"label":"x"}, {"label":"a","kind":"Text","category":"c","environment":"e"},
            {"label":"b","kind":"Text","category":"c","environment":"e","value":"v"}
        ]}"#;
        let (ok, skipped) = parse_backup(json).unwrap();
        assert_eq!(skipped, 3);
        assert_eq!(ok.len(), 1);
        assert!(!ok[0].confidential);
    }
}

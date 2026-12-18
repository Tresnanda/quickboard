//! Finding Items and clips the way the Summon panel lists them.
//!
//! Pure functions over what [`crate::Core::list_items`] and
//! [`crate::Core::list_clips`] return, so a UI filters its own snapshot on
//! every keystroke without a round trip. The rules are the v0.2.5 panel's
//! (`src/components/SummonPanel.tsx`):
//!
//! - **Scope** narrows to one Environment (by id), then one Category (by
//!   name, since the UI groups same-named Categories).
//! - **No query:** the scope's Items, most recent first (last used, else
//!   created; ties keep list order), up to [`SUMMON_MAX`].
//! - **A query:** Items whose label, Category or Environment contains it
//!   (case-insensitive), in list order, up to [`SUMMON_QUERY_ITEMS`].
//! - **Clips** fill the rest of the [`SUMMON_MAX`] rows: text clips only,
//!   newest first, matching the query on label, text, source app, "link"
//!   for URLs, or kind.

use crate::clips::{Clip, ClipKind};
use crate::model::Item;

/// Rows the panel lists at most.
pub const SUMMON_MAX: usize = 8;
/// Item rows a query lists at most; clips may fill the rest.
pub const SUMMON_QUERY_ITEMS: usize = 5;

/// What the panel is looking at.
#[derive(Clone, Copy, Debug, Default)]
pub struct SummonQuery<'a> {
    /// The typed text; surrounding whitespace is ignored.
    pub text: &'a str,
    /// An Environment id, or every Environment.
    pub environment_id: Option<&'a str>,
    /// A Category name within the scope, or every Category.
    pub category: Option<&'a str>,
}

/// The rows to show, board Items first.
#[derive(Debug, Default)]
pub struct SummonResults<'a> {
    pub items: Vec<&'a Item>,
    pub clips: Vec<&'a Clip>,
}

impl SummonResults<'_> {
    pub fn len(&self) -> usize {
        self.items.len() + self.clips.len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

/// When an Item was last touched: its last use, else its creation (ms).
pub fn recency(item: &Item) -> i64 {
    if item.last_used_at != 0 {
        item.last_used_at
    } else {
        item.created_at
    }
}

/// Items most recent first; equal times keep their order in `items`.
pub fn most_recent<'a>(items: impl IntoIterator<Item = &'a Item>) -> Vec<&'a Item> {
    let mut v: Vec<&Item> = items.into_iter().collect();
    v.sort_by_key(|i| std::cmp::Reverse(recency(i)));
    v
}

fn in_scope(item: &Item, q: &SummonQuery) -> bool {
    q.environment_id.is_none_or(|e| item.environment_id == e)
        && q.category.is_none_or(|c| item.category == c)
}

/// The Summon panel's rows for `q`.
pub fn summon<'a>(items: &'a [Item], clips: &'a [Clip], q: &SummonQuery) -> SummonResults<'a> {
    let needle = q.text.trim().to_lowercase();
    let scoped = items.iter().filter(|i| in_scope(i, q));
    let items: Vec<&Item> = if needle.is_empty() {
        let mut recent = most_recent(scoped);
        recent.truncate(SUMMON_MAX);
        recent
    } else {
        scoped
            .filter(|i| {
                [&i.label, &i.category, &i.environment]
                    .iter()
                    .any(|f| f.to_lowercase().contains(&needle))
            })
            .take(SUMMON_QUERY_ITEMS)
            .collect()
    };
    let room = SUMMON_MAX.saturating_sub(items.len());
    let clips = clips
        .iter()
        .filter(|c| c.kind == ClipKind::Text && clip_matches(c, q.text))
        .take(room)
        .collect();
    SummonResults { items, clips }
}

/// Collapse runs of whitespace to one space and trim.
pub fn compact(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Whether a clip matches `query` (an empty query matches every clip).
pub fn clip_matches(clip: &Clip, query: &str) -> bool {
    let q = compact(query).to_lowercase();
    if q.is_empty() {
        return true;
    }
    let kind = match clip.kind {
        ClipKind::Text => "text",
        ClipKind::Image => "image",
    };
    [
        clip.label.as_str(),
        clip.value.as_deref().unwrap_or(""),
        clip.source_app.as_deref().unwrap_or(""),
        if clip.is_url { "link" } else { "" },
        kind,
    ]
    .iter()
    .any(|v| compact(v).to_lowercase().contains(&q))
}

/// The Category names in scope (one Environment id, or all), once each, sorted.
/// Only Categories that hold an Item count, as the panel's chips do.
pub fn scope_categories(items: &[Item], environment_id: Option<&str>) -> Vec<String> {
    let mut names: Vec<String> = items
        .iter()
        .filter(|i| environment_id.is_none_or(|e| i.environment_id == e))
        .map(|i| i.category.clone())
        .collect();
    names.sort();
    names.dedup();
    names
}

//! Change events: core tells every subscriber what changed after each
//! committed write, so all windows (or a native UI) refresh from core instead
//! of broadcasting to each other.

use serde::Serialize;

use crate::Core;

/// What changed. Listeners refetch what they show of it.
#[derive(Serialize, Clone, Debug, PartialEq, Eq)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum Change {
    /// Items were added, edited, moved or deleted (their ids).
    Items { ids: Vec<String> },
    /// Environments or Categories changed (created, renamed, deleted).
    Taxonomy,
    /// Some appearance (tint, icon, content type, cover) changed.
    Appearance,
    /// The Clipboard history ring changed.
    Clips,
    /// The Tray's entries or lanes changed.
    Tray,
    /// Settings, profile or flags changed.
    Settings,
}

impl Change {
    /// A short stable name: `items`, `taxonomy`, `appearance`, `clips`,
    /// `tray`, `settings`.
    pub fn name(&self) -> &'static str {
        match self {
            Change::Items { .. } => "items",
            Change::Taxonomy => "taxonomy",
            Change::Appearance => "appearance",
            Change::Clips => "clips",
            Change::Tray => "tray",
            Change::Settings => "settings",
        }
    }
}

pub(crate) type Listener = Box<dyn Fn(&Change) + Send + Sync>;

impl Core {
    /// Call `f` after every committed change, on the thread that made it.
    /// `f` must not block for long; it may call back into core.
    pub fn subscribe(&self, f: impl Fn(&Change) + Send + Sync + 'static) {
        self.listeners
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .push(Box::new(f));
    }

    /// Notify listeners. Never called with the store locked.
    pub(crate) fn emit(&self, change: Change) {
        let listeners = self
            .listeners
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        for l in listeners.iter() {
            l(&change);
        }
    }
}

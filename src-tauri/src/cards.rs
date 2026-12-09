use crate::{
    LauncherError,
    config::Store,
    models::{Config, Folder, INVALID},
    targets::TargetKind,
};
use chrono::{DateTime, Utc};
use serde::Deserialize;
use std::{
    collections::HashMap,
    path::{Component, Path, PathBuf},
    time::SystemTime,
};
use tauri::{AppHandle, Manager};
use uuid::Uuid;

const MISSING: LauncherError =
    LauncherError::new("folder_missing", "This card no longer exists.");
const CHANGED: LauncherError = LauncherError::new(
    "order_changed",
    "The collection changed. Try sorting again.",
);
const FAILED: LauncherError = LauncherError::new("save_failed", "Could not update shortcuts.");

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CardFields {
    #[serde(default)]
    kind: TargetKind,
    name: String,
    path: String,
    category_id: Option<Uuid>,
    icon: String,
    color: String,
}

#[derive(Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Confirmations {
    duplicate: bool,
    unavailable: bool,
}

// Compare ordinary Windows paths without touching a disk or resolving network shares.
pub(crate) fn path_key(path: &Path) -> String {
    let mut result = PathBuf::new();
    for component in path.components() {
        match component {
            Component::ParentDir => {
                result.pop();
            }
            Component::CurDir => {}
            _ => result.push(component),
        }
    }
    result
        .to_string_lossy()
        .replace('/', "\\")
        .trim_end_matches('\\')
        .to_lowercase()
}

impl Store {
    fn save_card(
        &self,
        id: Option<Uuid>,
        fields: CardFields,
        confirmed: Confirmations,
    ) -> Result<Uuid, LauncherError> {
        let path = fields.path.trim();
        fields.kind.validate(path)?;
        let name = fields.name.trim();
        if name.is_empty() || name.chars().any(char::is_control) {
            return Err(LauncherError::new(
                "invalid_name",
                "Enter a card name.",
            ));
        }
        // Network metadata can be slow. Probe before taking the configuration write lock.
        match fields.kind.check(path) {
            Err(e) if e.code == "unavailable" && confirmed.unavailable => {}
            Err(e) => return Err(e),
            Ok(()) => {}
        }
        let key = fields.kind.key(path);
        self.update(|config| {
            if !confirmed.duplicate
                && config.folders.iter().any(|f| {
                    Some(f.id) != id && fields.kind == f.kind && f.kind.key(&f.path) == key
                })
            {
                return Err(LauncherError::new(
                    "duplicate",
                    "A shortcut with this path already exists.",
                ));
            }
            if fields
                .category_id
                .is_some_and(|id| !config.categories.iter().any(|c| c.id == id))
            {
                return Err(LauncherError::new(
                    "category_missing",
                    "This category no longer exists.",
                ));
            }
            let now: DateTime<Utc> = SystemTime::now().into();
            let folder = if let Some(id) = id {
                config
                    .folders
                    .iter_mut()
                    .find(|f| f.id == id)
                    .ok_or(MISSING)?
            } else {
                let order = match config.folders.iter().map(|f| f.order).max() {
                    Some(max) => max.checked_add(1).ok_or(INVALID)?,
                    None => 0,
                };
                config.folders.push(Folder {
                    kind: fields.kind,
                    id: Uuid::new_v4(),
                    name: String::new(),
                    path: String::new(),
                    category_id: None,
                    icon: String::new(),
                    color: String::new(),
                    order,
                    favorite: false,
                    created_at: now,
                    updated_at: now,
                    last_opened_at: None,
                });
                config.folders.last_mut().ok_or(INVALID)?
            };
            folder.name = name.into();
            folder.kind = fields.kind;
            folder.path = path.to_owned();
            folder.category_id = fields.category_id;
            folder.icon = fields.icon;
            folder.color = fields.color;
            folder.updated_at = now;
            Ok(folder.id)
        })
    }
}

#[derive(Deserialize)]
#[serde(
    tag = "type",
    rename_all = "snake_case",
    rename_all_fields = "camelCase"
)]
pub enum CardChange {
    Favorite {
        id: Uuid,
        value: bool,
    },
    Delete {
        id: Uuid,
    },
    Move {
        id: Uuid,
        category_id: Option<Uuid>,
    },
    Reorder {
        category_id: Option<Uuid>,
        ids: Vec<Uuid>,
    },
}

impl CardChange {
    fn apply(self, config: &mut Config) -> Result<(), LauncherError> {
        match self {
            Self::Favorite { id, value } => {
                let folder = config
                    .folders
                    .iter_mut()
                    .find(|f| f.id == id)
                    .ok_or(MISSING)?;
                folder.favorite = value;
                folder.updated_at = SystemTime::now().into();
            }
            Self::Delete { id } => {
                let index = config
                    .folders
                    .iter()
                    .position(|f| f.id == id)
                    .ok_or(MISSING)?;
                config.folders.remove(index);
            }
            Self::Move { id, category_id } => {
                let folder = config
                    .folders
                    .iter_mut()
                    .find(|f| f.id == id)
                    .ok_or(MISSING)?;
                folder.category_id = category_id;
                folder.updated_at = SystemTime::now().into();
            }
            Self::Reorder { category_id, ids } => {
                let affected: Vec<_> = config
                    .folders
                    .iter_mut()
                    .filter(|f| category_id.is_none() || f.category_id == category_id)
                    .collect();
                let mut slots: Vec<_> = affected.iter().map(|f| f.order).collect();
                slots.sort_unstable();
                if ids.len() != slots.len() {
                    return Err(CHANGED);
                }
                let positions: HashMap<_, _> = ids.into_iter().zip(slots).collect();
                for f in affected {
                    f.order = *positions.get(&f.id).ok_or(CHANGED)?;
                }
            }
        }
        Ok(())
    }
}

#[tauri::command]
pub async fn save_card(
    app: AppHandle,
    id: Option<Uuid>,
    fields: CardFields,
    confirmed: Confirmations,
) -> Result<Uuid, LauncherError> {
    tauri::async_runtime::spawn_blocking(move || {
        app.state::<Store>().save_card(id, fields, confirmed)
    })
    .await
    .map_err(|_| FAILED)?
}

#[tauri::command]
pub async fn change_cards(app: AppHandle, change: CardChange) -> Result<(), LauncherError> {
    tauri::async_runtime::spawn_blocking(move || {
        app.state::<Store>().update(|config| change.apply(config))
    })
    .await
    .map_err(|_| FAILED)?
}

#[cfg(test)]
mod tests;

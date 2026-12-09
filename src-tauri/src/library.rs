use crate::{LauncherError, config::Store, models::Config};
use chrono::{DateTime, Utc};
use serde::Deserialize;
use std::{
    sync::atomic::{AtomicUsize, Ordering},
    time::SystemTime,
};
use tauri::{AppHandle, Manager};
use uuid::Uuid;

const LIBRARY_ERROR: LauncherError = LauncherError::new(
    "library_failed",
    "Could not change library settings.",
);
const HISTORY_ERROR: LauncherError = LauncherError::new(
    "history_failed",
    "The folder opened, but its history could not be saved.",
);

#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ViewMode {
    Grid,
    Compact,
    List,
}

#[derive(Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum LibraryChange {
    View { mode: ViewMode },
    History { enabled: bool },
    ClearHistory,
}

impl LibraryChange {
    fn apply(self, config: &mut Config) {
        match self {
            Self::View { mode } => {
                config.settings.view_mode = match mode {
                    ViewMode::Grid => "grid",
                    ViewMode::Compact => "compact",
                    ViewMode::List => "list",
                }
                .into()
            }
            Self::History { enabled } => config.settings.show_recent = enabled,
            Self::ClearHistory => {
                for folder in &mut config.folders {
                    folder.last_opened_at = None;
                }
            }
        }
    }
}

impl Store {
    pub fn record_open(&self, id: Uuid, path: &str) -> Result<(), LauncherError> {
        self.update(|cfg| {
            if !cfg.settings.show_recent {
                return Ok(());
            }
            let folder = cfg
                .folders
                .iter_mut()
                .find(|f| id == f.id && f.path == path);
            if let Some(folder) = folder {
                folder.last_opened_at = Some(DateTime::<Utc>::from(SystemTime::now()));
                let mut recent: Vec<_> = cfg
                    .folders
                    .iter_mut()
                    .filter(|f| f.last_opened_at.is_some())
                    .collect();
                recent.sort_by_key(|f| std::cmp::Reverse(f.last_opened_at));
                for older in recent.into_iter().skip(10) {
                    older.last_opened_at = None;
                }
            }
            Ok(())
        })
        .map_err(|_| HISTORY_ERROR)
    }
}

#[tauri::command]
pub async fn change_library(app: AppHandle, change: LibraryChange) -> Result<(), LauncherError> {
    tauri::async_runtime::spawn_blocking(move || {
        app.state::<Store>().update(|cfg| {
            change.apply(cfg);
            Ok(())
        })
    })
    .await
    .map_err(|_| LIBRARY_ERROR)?
}

// The UI also limits its queue. Bound actual blocking Windows I/O at the IPC boundary.
static CHECKS: AtomicUsize = AtomicUsize::new(0);
struct Probe;
impl Drop for Probe {
    fn drop(&mut self) {
        CHECKS.fetch_sub(1, Ordering::Release);
    }
}

#[tauri::command]
pub async fn check_saved_folder(app: AppHandle, id: Uuid) -> Result<(String, bool), LauncherError> {
    let active = CHECKS.fetch_add(1, Ordering::AcqRel);
    let permit = Probe;
    if active >= 3 {
        return Err(LauncherError::new(
            "probe_busy",
            "A folder check is already running.",
        ));
    }
    tauri::async_runtime::spawn_blocking(move || {
        let _permit = permit;
        let (kind, path, _) = app.state::<Store>().saved_folder(id)?;
        let available = kind.check(&path).is_ok();
        Ok((path, available))
    })
    .await
    .map_err(|_| LauncherError::new("probe_failed", "Could not check folder availability."))?
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::decode;
    use serde_json::json;
    use std::fs;

    #[test]
    fn history_retains_ten_skips_disabled_and_clears_without_losing_favorites() {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::new(dir.path().into());
        let paths: Vec<_> = (0..12).map(|i| dir.path().join(i.to_string())).collect();
        let ids: Vec<_> = paths.iter().map(|_| Uuid::new_v4()).collect();
        let read = || decode(&fs::read(dir.path().join("config.json")).unwrap()).unwrap();
        store.update(|cfg| {
            assert!(!cfg.settings.show_recent && !cfg.settings.show_favorites);
            LibraryChange::History { enabled: true }.apply(cfg);
            for (i,path) in paths.iter().enumerate() {
                cfg.folders.push(serde_json::from_value(json!({
                    "id":ids[i],"name":"Документы","path":path,"categoryId":null,"color":"#DCB264","icon":"folder",
                    "order":i,"favorite":true,"createdAt":"2026-01-01T10:00:00Z","updatedAt":"2026-01-01T10:00:00Z","lastOpenedAt":null
                })).unwrap());
            }
            Ok(())
        }).unwrap();
        for (i, path) in paths.iter().enumerate() {
            store.record_open(ids[i], path.to_str().unwrap()).unwrap();
        }
        let data = read();
        assert_eq!(
            data.folders
                .iter()
                .filter(|f| f.last_opened_at.is_some())
                .count(),
            10
        );
        assert!(data.folders[0].last_opened_at.is_none());
        store
            .record_open(ids[0], paths[1].to_str().unwrap())
            .unwrap();
        assert!(read().folders[0].last_opened_at.is_none());
        store
            .record_open(ids[0], paths[0].to_str().unwrap())
            .unwrap();
        assert!(read().folders[0].last_opened_at.is_some());
        store
            .update(|cfg| {
                LibraryChange::History { enabled: false }.apply(cfg);
                Ok(())
            })
            .unwrap();
        store
            .record_open(ids[1], paths[1].to_str().unwrap())
            .unwrap();
        assert!(read().folders[1].last_opened_at.is_none());
        store
            .update(|cfg| {
                LibraryChange::ClearHistory.apply(cfg);
                Ok(())
            })
            .unwrap();
        assert!(
            read()
                .folders
                .iter()
                .all(|f| f.favorite && f.last_opened_at.is_none())
        );
    }
}

use crate::{
    LauncherError,
    models::{Category, Config, INVALID, decode},
};
use serde::Serialize;
use std::{
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
    sync::Mutex,
};
use tauri::{AppHandle, Manager};
use tempfile::NamedTempFile;
use uuid::Uuid;

const IO_ERROR: LauncherError = LauncherError::new(
    "config_io",
    "Could not read or save the configuration. Check access to the data folder.",
);
const DAMAGED: LauncherError = LauncherError::new(
    "config_damaged",
    "The configuration is damaged and no valid backup is available. The original files have been kept.",
);

pub struct Store {
    pub(crate) dir: PathBuf,
    writer: Mutex<()>,
}

#[derive(Serialize)]
pub struct Snapshot {
    pub(crate) config: Config,
    pub(crate) restored: bool,
}

fn read(path: &Path) -> Result<Option<Vec<u8>>, LauncherError> {
    match fs::read(path) {
        Ok(bytes) => Ok(Some(bytes)),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(_) => Err(IO_ERROR),
    }
}

pub(crate) fn write_atomic(path: &Path, bytes: &[u8]) -> Result<(), LauncherError> {
    let mut tmp = NamedTempFile::new_in(path.parent().ok_or(IO_ERROR)?).map_err(|_| IO_ERROR)?;
    tmp.write_all(bytes)
        .and_then(|_| tmp.as_file().sync_all())
        .map_err(|_| IO_ERROR)?;
    tmp.persist(path).map_err(|_| IO_ERROR)?;
    Ok(())
}

pub(crate) fn encode(config: &Config) -> Result<Vec<u8>, LauncherError> {
    serde_json::to_vec_pretty(config).map_err(|_| INVALID)
}

impl Store {
    pub fn saved_folder(
        &self,
        id: Uuid,
    ) -> Result<(crate::targets::TargetKind, String, bool), LauncherError> {
        let config = self.snapshot()?.config;
        let folder = config
            .folders
            .into_iter()
            .find(|f| f.id == id)
            .ok_or(LauncherError::new(
                "folder_missing",
                "This card no longer exists.",
            ))?;
        Ok((folder.kind, folder.path, config.settings.hide_after_open))
    }

    pub fn new(dir: PathBuf) -> Self {
        Self {
            dir,
            writer: Mutex::new(()),
        }
    }

    fn archive(&self, bytes: &[u8]) -> Result<(), LauncherError> {
        let name = format!("config.corrupt-{}.json", Uuid::new_v4());
        write_atomic(&self.dir.join(name), bytes)
    }

    // Called with writer held, including during first start and recovery.
    fn load(&self) -> Result<Snapshot, LauncherError> {
        fs::create_dir_all(&self.dir).map_err(|_| IO_ERROR)?;
        let main = self.dir.join("config.json");
        let backup = self.dir.join("config.backup.json");
        let primary = read(&main)?;
        if let Some(bytes) = &primary {
            match decode(bytes) {
                Ok(config) => {
                    return Ok(Snapshot {
                        config,
                        restored: false,
                    });
                }
                Err(e) if e.code == "invalid_config" => {}
                Err(e) => return Err(e),
            }
        }
        if let Some(bytes) = read(&backup)? {
            let config = decode(&bytes).map_err(|e| {
                if e.code == "invalid_config" {
                    DAMAGED
                } else {
                    e
                }
            })?;
            if let Some(original) = &primary {
                self.archive(original)?;
            }
            write_atomic(&main, &bytes)?;
            return Ok(Snapshot {
                config,
                restored: true,
            });
        }
        if primary.is_some() {
            return Err(DAMAGED);
        }
        let mut config = Config::default();
        if let Some(language) = crate::i18n::installed_language() {
            config.settings.language = language;
        }
        let bytes = encode(&config)?;
        write_atomic(&backup, &bytes)?;
        write_atomic(&main, &bytes)?;
        Ok(Snapshot {
            config,
            restored: false,
        })
    }

    pub(crate) fn snapshot(&self) -> Result<Snapshot, LauncherError> {
        let _lock = self.writer.lock().map_err(|_| IO_ERROR)?;
        self.load()
    }

    pub(crate) fn update<T>(
        &self,
        edit: impl FnOnce(&mut Config) -> Result<T, LauncherError>,
    ) -> Result<T, LauncherError> {
        let _lock = self.writer.lock().map_err(|_| IO_ERROR)?;
        let mut config = self.load()?.config;
        let previous = encode(&config)?;
        let result = edit(&mut config)?;
        config.validate()?;
        let next = encode(&config)?;
        if next == previous {
            return Ok(result);
        }
        self.backup(&previous)?;
        write_atomic(&self.dir.join("config.json"), &next)?;
        Ok(result)
    }

    pub(crate) fn clear_collection(&self) -> Result<(), LauncherError> {
        self.update(|cfg| {
            let exports = self.dir.join("exports");
            let export_error = LauncherError::new("export_failed", "Could not save the JSON export. Your collection is unchanged.");
            fs::create_dir_all(&exports).map_err(|_| export_error)?;
            let now: chrono::DateTime<chrono::Utc> = std::time::SystemTime::now().into();
            let name = format!("QuickSpace-{}-{}.json", now.format("%Y%m%d-%H%M%SZ"), Uuid::new_v4());
            write_atomic(&exports.join(name), &encode(cfg)?).map_err(|_| export_error)?;
            cfg.categories.clear();
            cfg.folders.clear();
            cfg.settings.last_category_id = None;
            Ok(())
        })
    }

    pub fn backup_for_import(&self) -> Result<Vec<u8>, LauncherError> {
        let _lock = self.writer.lock().map_err(|_| IO_ERROR)?;
        let bytes = encode(&self.load()?.config)?;
        self.backup(&bytes)?;
        Ok(bytes)
    }

    fn backup(&self, previous: &[u8]) -> Result<(), LauncherError> {
        let backup = self.dir.join("config.backup.json");
        if let Some(bytes) = read(&backup)? {
            if let Err(error) = decode(&bytes) {
                if error.code != "invalid_config" {
                    return Err(error);
                }
                self.archive(&bytes)?;
            }
        }
        write_atomic(&backup, previous)
    }

    fn add_category(&self, name: String, color: String) -> Result<Uuid, LauncherError> {
        self.update(|config| {
            let order = match config.categories.iter().map(|c| c.order).max() {
                Some(n) => n.checked_add(1).ok_or(INVALID)?,
                None => 0,
            };
            let id = Uuid::new_v4();
            config.categories.push(Category {
                id,
                name: name.trim().into(),
                color,
                order,
            });
            Ok(id)
        })
    }
}

#[tauri::command]
pub async fn get_config(app: AppHandle) -> Result<Snapshot, LauncherError> {
    tauri::async_runtime::spawn_blocking(move || app.state::<Store>().snapshot())
        .await
        .map_err(|_| IO_ERROR)?
}

#[tauri::command]
pub async fn create_category(
    app: AppHandle,
    name: String,
    color: String,
) -> Result<Uuid, LauncherError> {
    tauri::async_runtime::spawn_blocking(move || app.state::<Store>().add_category(name, color))
        .await
        .map_err(|_| IO_ERROR)?
}

#[cfg(test)]
mod tests;

#[derive(serde::Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum CategoryEdit {
    Update {
        id: Uuid,
        name: String,
        color: String,
    },
    Delete {
        id: Uuid,
    },
    Reorder {
        ids: Vec<Uuid>,
    },
}

impl CategoryEdit {
    fn apply(self, config: &mut Config) -> Result<(), LauncherError> {
        let missing = LauncherError::new(
            "category_missing",
            "The category list changed. Try again.",
        );
        match self {
            Self::Update { id, name, color } => {
                let category = config
                    .categories
                    .iter_mut()
                    .find(|c| c.id == id)
                    .ok_or(missing)?;
                category.name = name.trim().into();
                category.color = color;
            }
            Self::Delete { id } => {
                let index = config
                    .categories
                    .iter()
                    .position(|c| c.id == id)
                    .ok_or(missing)?;
                config.categories.remove(index);
                for folder in &mut config.folders {
                    if folder.category_id == Some(id) {
                        folder.category_id = None;
                    }
                }
                if config.settings.last_category_id
                    == Some(crate::models::SelectedTab::Category(id))
                {
                    config.settings.last_category_id = None;
                }
            }
            Self::Reorder { ids } => {
                let order: std::collections::HashMap<_, _> =
                    ids.iter().enumerate().map(|(i, id)| (*id, i)).collect();
                if ids.len() != config.categories.len() || order.len() != ids.len() {
                    return Err(missing);
                }
                for category in &mut config.categories {
                    category.order = u32::try_from(*order.get(&category.id).ok_or(missing)?)
                        .map_err(|_| INVALID)?;
                }
            }
        }
        Ok(())
    }
}

#[tauri::command]
pub async fn edit_category(app: AppHandle, edit: CategoryEdit) -> Result<(), LauncherError> {
    tauri::async_runtime::spawn_blocking(move || {
        app.state::<Store>().update(|config| edit.apply(config))
    })
    .await
    .map_err(|_| IO_ERROR)?
}

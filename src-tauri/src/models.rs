use crate::{LauncherError, targets::TargetKind};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use tauri_plugin_global_shortcut::Shortcut;
use uuid::Uuid;

pub const SCHEMA: u32 = 1;
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(untagged)]
pub enum SelectedTab {
    Category(Uuid),
    System(SystemTab),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum SystemTab {
    Favorite,
    Recent,
}
pub const INVALID: LauncherError = LauncherError::new(
    "invalid_config",
    "Invalid configuration structure or values.",
);

#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Config {
    pub schema_version: u32,
    pub settings: Settings,
    pub categories: Vec<Category>,
    pub folders: Vec<Folder>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Settings {
    pub theme: String,
    pub language: String,
    pub global_shortcut: String,
    pub autostart: bool,
    pub start_minimized: bool,
    pub hide_after_open: bool,
    pub hide_on_blur: bool,
    pub remember_category: bool,
    pub confirm_delete: bool,
    pub show_recent: bool,
    #[serde(default)]
    pub show_favorites: bool,
    pub view_mode: String,
    pub window_width: u32,
    pub window_max_height: u32,
    pub window_position: String,
    pub background_opacity: u8,
    pub last_category_id: Option<SelectedTab>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            schema_version: SCHEMA,
            settings: Settings {
                theme: "system".into(),
                language: "en".into(),
                global_shortcut: "Ctrl+Alt+Space".into(),
                autostart: false,
                start_minimized: true,
                hide_after_open: true,
                hide_on_blur: true,
                remember_category: true,
                confirm_delete: true,
                show_recent: false,
                show_favorites: false,
                view_mode: "grid".into(),
                window_width: 720,
                window_max_height: 600,
                window_position: "center".into(),
                background_opacity: 100,
                last_category_id: None,
            },
            categories: Vec::new(),
            folders: Vec::new(),
        }
    }
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Category {
    pub id: Uuid,
    pub name: String,
    pub color: String,
    pub order: u32,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Folder {
    #[serde(default, skip_serializing_if = "TargetKind::is_folder")]
    pub kind: TargetKind,
    pub id: Uuid,
    pub name: String,
    pub path: String,
    pub category_id: Option<Uuid>,
    pub icon: String,
    pub color: String,
    pub order: u32,
    pub favorite: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub last_opened_at: Option<DateTime<Utc>>,
}

fn valid_label(name: &str, color: &str) -> bool {
    !name.trim().is_empty()
        && !name.chars().any(char::is_control)
        && color
            .strip_prefix('#')
            .is_some_and(|hex| hex.len() == 6 && hex.bytes().all(|b| b.is_ascii_hexdigit()))
}

impl Config {
    pub fn validate(&self) -> Result<(), LauncherError> {
        let s = &self.settings;
        if self.schema_version != SCHEMA
            || !crate::i18n::supported(&s.language)
            || !matches!(s.theme.as_str(), "system" | "light" | "dark")
            || !matches!(s.view_mode.as_str(), "grid" | "compact" | "list")
            || !matches!(s.window_position.as_str(), "center" | "top" | "cursor")
            || s.global_shortcut.parse::<Shortcut>().is_err()
            || s.window_width == 0
            || s.window_max_height == 0
            || s.background_opacity > 100
        {
            return Err(INVALID);
        }
        let mut ids = HashSet::new();
        let mut orders = HashSet::new();
        for c in &self.categories {
            if c.id.is_nil()
                || !ids.insert(c.id)
                || !orders.insert(c.order)
                || !valid_label(&c.name, &c.color)
            {
                return Err(INVALID);
            }
        }
        let categories = ids.clone();
        if matches!(s.last_category_id, Some(SelectedTab::Category(id)) if !categories.contains(&id))
        {
            return Err(INVALID);
        }
        orders.clear();
        for f in &self.folders {
            if f.id.is_nil()
                || !ids.insert(f.id)
                || !orders.insert(f.order)
                || !valid_label(&f.name, &f.color)
                || f.category_id.is_some_and(|id| !categories.contains(&id))
                || f.kind.validate(&f.path).is_err()
                || !matches!(
                    f.icon.as_str(),
                    "folder"
                        | "folder-open"
                        | "file-text"
                        | "download"
                        | "image"
                        | "camera"
                        | "video"
                        | "music"
                        | "code"
                        | "briefcase"
                        | "archive"
                        | "book"
                        | "graduation-cap"
                        | "star"
                        | "heart"
                        | "hard-drive"
                        | "globe"
                        | "terminal"
                        | "settings"
                        | "package"
                )
            {
                return Err(INVALID);
            }
        }
        Ok(())
    }
}

pub fn decode(bytes: &[u8]) -> Result<Config, LauncherError> {
    #[derive(Deserialize)]
    struct Header {
        #[serde(rename = "schemaVersion")]
        version: u64,
    }
    let header: Header = serde_json::from_slice(bytes).map_err(|_| INVALID)?;
    // Dispatch by version before interpreting any version-specific fields.
    match header.version {
        v if v == u64::from(SCHEMA) => {
            let config: Config = serde_json::from_slice(bytes).map_err(|_| INVALID)?;
            config.validate()?;
            Ok(config)
        }
        _ => Err(LauncherError::new(
            "unsupported_schema",
            "Unsupported configuration version. The files are unchanged.",
        )),
    }
}

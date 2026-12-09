use crate::autostart;
use crate::models::SelectedTab;
use crate::{
    LauncherError,
    config::Store,
    models::{Config, Settings},
    shortcuts, tray, window,
};
use serde::Deserialize;
use std::sync::{Mutex, RwLock};
use tauri::{AppHandle, Emitter, Manager};

pub struct Preferences {
    values: RwLock<Settings>,
    transaction: Mutex<()>,
    notice: Mutex<(bool, bool)>,
}
impl Preferences {
    pub fn new(values: Settings, first: bool, restored: bool) -> Self {
        Self {
            values: RwLock::new(values),
            transaction: Mutex::new(()),
            notice: Mutex::new((first, restored)),
        }
    }
}

pub fn current(app: &AppHandle) -> Settings {
    app.state::<Preferences>()
        .values
        .read()
        .unwrap_or_else(|e| e.into_inner())
        .clone()
}

#[tauri::command]
pub fn startup_notice(state: tauri::State<'_, Preferences>) -> (bool, bool) {
    std::mem::take(&mut *state.notice.lock().unwrap_or_else(|e| e.into_inner()))
}

#[derive(Deserialize)]
#[serde(tag = "type", content = "value", rename_all = "snake_case")]
pub enum Setting {
    Language(String),
    Theme(String),
    Width(u32),
    Height(u32),
    Position(String),
    Opacity(u8),
    StartMinimized(bool),
    HideAfterOpen(bool),
    HideOnBlur(bool),
    RememberCategory(bool),
    ConfirmDelete(bool),
    ShowFavorites(bool),
    Autostart(bool),
    Shortcut(String),
    Category(Option<SelectedTab>),
}

impl Setting {
    fn apply(self, prefs: &mut Settings) {
        match self {
            Self::Language(v) => prefs.language = v,
            Self::Theme(v) => prefs.theme = v,
            Self::Width(v) => prefs.window_width = v,
            Self::Height(v) => prefs.window_max_height = v,
            Self::Position(v) => prefs.window_position = v,
            Self::Opacity(v) => prefs.background_opacity = v,
            Self::StartMinimized(v) => prefs.start_minimized = v,
            Self::HideAfterOpen(v) => prefs.hide_after_open = v,
            Self::HideOnBlur(v) => prefs.hide_on_blur = v,
            Self::ConfirmDelete(v) => prefs.confirm_delete = v,
            Self::ShowFavorites(v) => prefs.show_favorites = v,
            Self::RememberCategory(v) => {
                prefs.remember_category = v;
                if !v {
                    prefs.last_category_id = None;
                }
            }
            Self::Category(v) => {
                if prefs.remember_category {
                    prefs.last_category_id = v;
                }
            }
            Self::Autostart(v) => prefs.autostart = v,
            Self::Shortcut(v) => prefs.global_shortcut = v.trim().to_owned(),
        }
    }
}

// Hold this gate through OS changes, file replacement, compensation and cache publication.
pub fn commit(
    app: &AppHandle,
    force_shortcut: bool,
    sync_auto: bool,
    change: impl FnOnce(&mut Config) -> Result<(), LauncherError>,
) -> Result<(), LauncherError> {
    let runtime = app.state::<Preferences>();
    let _guard = runtime
        .transaction
        .lock()
        .unwrap_or_else(|e| e.into_inner());
    let active = shortcuts::current_shortcut(app.state());
    let mut undo_key = false;
    let mut undo_auto = None;
    let result = app.state::<Store>().update(|cfg| {
        let old_key = cfg.settings.global_shortcut.clone();
        let old_auto = cfg.settings.autostart;
        change(cfg)?;
        cfg.validate()?;
        let next = &cfg.settings;
        if old_key != next.global_shortcut || force_shortcut {
            shortcuts::replace(app, Some(&next.global_shortcut))?;
            undo_key = true;
        }
        if old_auto != next.autostart || sync_auto {
            let actual = autostart::enabled(app)?;
            if actual != next.autostart {
                undo_auto = Some(actual);
                autostart::set(app, next.autostart)?;
            }
        }
        Ok(next.clone())
    });
    let updated = match result {
        Ok(v) => v,
        Err(e) => {
            let auto = undo_auto.map(|old| autostart::set(app, old)).transpose();
            let key = if undo_key {
                shortcuts::replace(app, active.as_deref())
            } else {
                Ok(())
            };
            if auto.is_err() || key.is_err() {
                return Err(LauncherError::new(
                    "rollback_failed",
                    "Previous settings were kept. Check the keyboard shortcut and Windows startup.",
                ));
            }
            return Err(e);
        }
    };
    let (geometry_changed, language_changed) = {
        let mut cached = runtime.values.write().unwrap_or_else(|e| e.into_inner());
        let changed = cached.window_width != updated.window_width
            || cached.window_max_height != updated.window_max_height
            || cached.window_position != updated.window_position;
        let language_changed = cached.language != updated.language;
        *cached = updated.clone();
        (changed, language_changed)
    };
    if geometry_changed {
        window::report(app, window::resize_current(app));
    }
    tray::set_autostart(app, updated.autostart);
    if language_changed {
        window::report(app, tray::set_language(app, &updated.language));
    }
    Ok(())
}

#[tauri::command]
pub async fn update_setting(app: AppHandle, setting: Setting) -> Result<(), LauncherError> {
    tauri::async_runtime::spawn_blocking(move || {
        let key = matches!(setting, Setting::Shortcut(_));
        let auto = matches!(setting, Setting::Autostart(_));
        commit(&app, key, auto, |cfg| {
            setting.apply(&mut cfg.settings);
            Ok(())
        })
    })
    .await
    .map_err(|_| LauncherError::new("settings_failed", "Could not save settings."))?
}

pub fn toggle_from_tray(app: AppHandle) {
    tauri::async_runtime::spawn_blocking(move || {
        if let Err(e) = commit(&app, false, true, |cfg| {
            cfg.settings.autostart = !cfg.settings.autostart;
            Ok(())
        }) {
            tray::set_autostart(&app, current(&app).autostart);
            window::report(&app, window::show(&app));
            let _ = app.emit("launcher-error", e);
        } else {
            let _ = app.emit("settings-changed", ());
        }
    });
}

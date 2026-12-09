use crate::{LauncherError, window};
use std::sync::Mutex;
use tauri::{AppHandle, Manager};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut, ShortcutState};

#[derive(Default)]
pub struct ActiveShortcut(Mutex<Option<String>>);

#[tauri::command]
pub fn current_shortcut(state: tauri::State<'_, ActiveShortcut>) -> Option<String> {
    state.0.lock().unwrap_or_else(|e| e.into_inner()).clone()
}

// Native changes are serialized by the settings transaction. Never hold a mutex
// needed by the UI thread while waiting for Windows to register a shortcut.
pub fn replace(app: &AppHandle, name: Option<&str>) -> Result<(), LauncherError> {
    let state = app.state::<ActiveShortcut>();
    let old_name = current_shortcut(state.clone());
    let previous = old_name.as_deref().and_then(|s| s.parse::<Shortcut>().ok());
    let next = name.map(str::parse::<Shortcut>).transpose().map_err(|_| {
        LauncherError::new(
            "invalid_shortcut",
            "Enter a keyboard shortcut, for example Ctrl+Alt+Space.",
        )
    })?;
    if next != previous {
        let manager = app.global_shortcut();
        if let Some(key) = next {
            manager
                .on_shortcut(key, |app, _, event| {
                    if event.state() == ShortcutState::Pressed {
                        window::report(app, window::toggle(app));
                    }
                })
                .map_err(|_| {
                    LauncherError::new(
                        "shortcut_conflict",
                        "Windows could not register that shortcut. Choose another.",
                    )
                })?;
        }
        if let Some(key) = previous {
            if manager.unregister(key).is_err() {
                if let Some(key) = next {
                    let _ = manager.unregister(key);
                }
                return Err(LauncherError::new(
                    "shortcut_change",
                    "Could not replace the previous shortcut.",
                ));
            }
        }
    }
    *state.0.lock().unwrap_or_else(|e| e.into_inner()) = name.map(str::to_owned);
    Ok(())
}

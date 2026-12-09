#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod autostart;
mod cards;
mod config;
mod data;
mod folders;
mod i18n;
mod library;
mod models;
mod runtime;
mod settings;
mod shortcuts;
mod targets;
mod tray;
mod window;

use std::sync::atomic::{AtomicBool, Ordering};
use tauri::{Manager, WindowEvent};

#[derive(Clone, Copy, Debug, serde::Serialize)]
struct LauncherError {
    code: &'static str,
    message: &'static str,
}

impl LauncherError {
    const fn new(code: &'static str, message: &'static str) -> Self {
        Self { code, message }
    }
}

#[derive(Default)]
struct FolderActivity {
    busy: AtomicBool,
    picking: AtomicBool,
    editor: AtomicBool,
}

#[tauri::command]
fn set_editor_open(open: bool, state: tauri::State<'_, FolderActivity>) {
    state.editor.store(open, Ordering::Release);
}

fn main() {
    runtime::locate_webview();
    let context = tauri::generate_context!();
    let result = tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _, _| {
            window::report(app, window::show(app));
        }))
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .plugin(tauri_plugin_dialog::init())
        .manage(FolderActivity::default())
        .manage(shortcuts::ActiveShortcut::default())
        .invoke_handler(tauri::generate_handler![
            config::get_config,
            config::create_category,
            config::edit_category,
            folders::open_saved_folder,
            library::change_library,
            library::check_saved_folder,
            set_editor_open,
            cards::save_card,
            cards::change_cards,
            folders::pick_card_path,
            window::set_launcher_height,
            shortcuts::current_shortcut,
            settings::startup_notice,
            settings::update_setting,
            data::data_action,
            window::hide_launcher,
        ])
        .setup(|app| {
            let app = app.handle();
            let dir = app.path().app_local_data_dir()?;
            let first =
                !dir.join("config.json").exists() && !dir.join("config.backup.json").exists();
            let store = config::Store::new(dir);
            let loaded = store.snapshot();
            let invalid = loaded.is_err();
            let restored = loaded.as_ref().is_ok_and(|s| s.restored);
            let mut prefs = loaded
                .map(|s| s.config.settings)
                .unwrap_or_else(|_| models::Config::default().settings);
            // Reflect an external Windows change. Starting the app never enables autostart.
            if let Ok(actual) = autostart::enabled(app) {
                if !invalid
                    && actual != prefs.autostart
                    && store
                        .update(|cfg| {
                            cfg.settings.autostart = actual;
                            Ok(())
                        })
                        .is_ok()
                {
                    prefs.autostart = actual;
                }
            }
            app.manage(settings::Preferences::new(prefs.clone(), first, restored));
            app.manage(store);
            tray::install(app)?;
            let key_failed = shortcuts::replace(app, Some(&prefs.global_shortcut)).is_err();
            if first || invalid || restored || key_failed || !prefs.start_minimized {
                window::show(app)?;
            }
            Ok(())
        })
        .on_window_event(|window, event| {
            let app = window.app_handle();
            match event {
                WindowEvent::CloseRequested { api, .. } => {
                    api.prevent_close();
                    window::report(app, window::hide(app));
                }
                WindowEvent::Focused(false) => window::hide_on_blur(window.clone()),
                _ => {}
            }
        })
        .run(context);

    if let Err(error) = result {
        eprintln!("{error}");
        use windows_sys::Win32::UI::WindowsAndMessaging::{MB_ICONERROR, MessageBoxW};
        use windows_sys::w;
        let language = i18n::installed_language().unwrap_or_else(|| "en".into());
        let message: Vec<u16> = i18n::text(&language, "QuickSpace could not start.")
            .encode_utf16().chain(Some(0)).collect();
        unsafe {
            MessageBoxW(
                std::ptr::null_mut(),
                message.as_ptr(),
                w!("QuickSpace"),
                MB_ICONERROR,
            );
        }
        std::process::exit(1);
    }
}

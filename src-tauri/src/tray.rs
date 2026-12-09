use tauri::{
    AppHandle, Emitter, Manager,
    menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, VK_LBUTTON};

pub fn install(app: &AppHandle) -> Result<(), Box<dyn std::error::Error>> {
    let open = MenuItem::with_id(app, "show", "Open QuickSpace", true, None::<&str>)?;
    let exit = MenuItem::with_id(app, "quit", "Exit", true, None::<&str>)?;
    let separator = PredefinedMenuItem::separator(app)?;
    let add = MenuItem::with_id(app, "add", "Add folder", true, None::<&str>)?;
    let settings = MenuItem::with_id(app, "settings", "Settings", true, None::<&str>)?;
    let auto = CheckMenuItem::with_id(
        app,
        "autostart",
        "Start with Windows",
        true,
        crate::settings::current(app).autostart,
        None::<&str>,
    )?;
    let menu = Menu::with_items(app, &[&open, &add, &settings, &auto, &separator, &exit])?;
    app.manage(auto);
    app.manage([(open, "Open QuickSpace"), (add, "Add folder"), (settings, "Settings"), (exit, "Exit")]);
    set_language(app, &crate::settings::current(app).language)?;
    let icon = app
        .default_window_icon()
        .ok_or("The QuickSpace icon is missing")?;
    TrayIconBuilder::with_id("launcher")
        .icon(icon.clone())
        .tooltip("QuickSpace")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id().as_ref() {
            "show" => crate::window::report(app, crate::window::show(app)),
            action @ ("add" | "settings") => {
                if !app
                    .state::<crate::FolderActivity>()
                    .picking
                    .load(std::sync::atomic::Ordering::Acquire)
                {
                    crate::window::report(
                        app,
                        crate::window::show(app).and_then(|_| app.emit("tray-action", action)),
                    );
                }
            }
            "autostart" => crate::settings::toggle_from_tray(app.clone()),
            "quit" => app.exit(0),
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                let app = tray.app_handle();
                crate::window::report(app, crate::window::toggle(app));
            }
        })
        .build(app)?;
    Ok(())
}

pub fn set_autostart(app: &AppHandle, enabled: bool) {
    if let Some(item) = app.try_state::<CheckMenuItem<tauri::Wry>>() {
        crate::window::report(app, item.set_checked(enabled));
    }
}

pub fn set_language(app: &AppHandle, language: &str) -> tauri::Result<()> {
    type Labels = [(MenuItem<tauri::Wry>, &'static str); 4];
    for (item, source) in app.state::<Labels>().inner() {
        item.set_text(crate::i18n::text(language, source))?;
    }
    app.state::<CheckMenuItem<tauri::Wry>>().set_text(crate::i18n::text(language, "Start with Windows"))
}

// Clicking the tray can take focus before Windows sends the icon's button-up event.
pub fn click_in_progress(app: &AppHandle) -> bool {
    if unsafe { GetAsyncKeyState(i32::from(VK_LBUTTON)) } >= 0 {
        return false;
    }
    let Some(rect) = app
        .tray_by_id("launcher")
        .and_then(|tray| tray.rect().ok().flatten())
    else {
        return false;
    };
    let Ok(cursor) = app.cursor_position() else {
        return false;
    };
    let pos = rect.position.to_physical::<f64>(1.0);
    let size = rect.size.to_physical::<f64>(1.0);
    (pos.x..pos.x + size.width).contains(&cursor.x)
        && (pos.y..pos.y + size.height).contains(&cursor.y)
}

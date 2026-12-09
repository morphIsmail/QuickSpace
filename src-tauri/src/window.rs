use crate::models::Settings;
use crate::{FolderActivity, LauncherError};
use std::sync::atomic::AtomicU32;
use std::{mem::size_of, sync::atomic::Ordering};
use tauri::{AppHandle, Emitter, Manager, PhysicalPosition, PhysicalSize};
static CONTENT_HEIGHT: AtomicU32 = AtomicU32::new(360);
use tauri_plugin_dialog::{DialogExt, MessageDialogKind};
use windows_sys::Win32::{
    Graphics::Gdi::{GetMonitorInfoW, MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromWindow},
    UI::WindowsAndMessaging::GetForegroundWindow,
};

fn foreground_point() -> Option<PhysicalPosition<f64>> {
    let mut info = MONITORINFO {
        cbSize: size_of::<MONITORINFO>() as u32,
        ..Default::default()
    };
    // The foreground HWND and monitor are borrowed. GetMonitorInfoW fills the sized buffer.
    unsafe {
        let hwnd = GetForegroundWindow();
        if hwnd.is_null()
            || GetMonitorInfoW(MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST), &mut info) == 0
        {
            return None;
        }
    }
    let rect = info.rcWork;
    Some(PhysicalPosition::new(
        (f64::from(rect.left) + f64::from(rect.right)) / 2.0,
        (f64::from(rect.top) + f64::from(rect.bottom)) / 2.0,
    ))
}

fn layout(
    origin: PhysicalPosition<i32>,
    area: PhysicalSize<u32>,
    scale: f64,
    height: u32,
    prefs: &Settings,
    cursor: Option<PhysicalPosition<f64>>,
) -> (PhysicalPosition<i32>, PhysicalSize<u32>) {
    let size = PhysicalSize::new(
        ((f64::from(prefs.window_width.max(360)) * scale).round() as u32).min(area.width),
        ((f64::from(height.max(200).min(prefs.window_max_height.max(200))) * scale).round() as u32)
            .min(area.height),
    );
    let mut pos = PhysicalPosition::new(
        origin.x + ((area.width - size.width) / 2) as i32,
        origin.y + ((area.height - size.height) / 2) as i32,
    );
    if prefs.window_position == "top" {
        pos.y = origin.y + ((16.0 * scale) as i32).min((area.height - size.height) as i32);
    } else if prefs.window_position == "cursor" {
        if let Some(point) = cursor {
            pos.x =
                (point.x as i32 + 12).clamp(origin.x, origin.x + (area.width - size.width) as i32);
            pos.y = (point.y as i32 + 12)
                .clamp(origin.y, origin.y + (area.height - size.height) as i32);
        }
    }
    (pos, size)
}

pub fn show(app: &AppHandle) -> tauri::Result<()> {
    let Some(window) = app.get_webview_window("main") else {
        return Ok(());
    };
    if app
        .state::<FolderActivity>()
        .picking
        .load(Ordering::Acquire)
    {
        return Ok(());
    }
    place(app, true)?;
    window.show()?;
    window.set_focus()?;
    window.emit("launcher-shown", ())
}

pub fn resize_current(app: &AppHandle) -> tauri::Result<()> {
    place(app, false)
}

fn place(app: &AppHandle, opening: bool) -> tauri::Result<()> {
    let Some(window) = app.get_webview_window("main") else {
        return Ok(());
    };
    let prefs = crate::settings::current(app);
    let cursor = app.cursor_position().ok();
    let point = if prefs.window_position == "cursor" {
        cursor
    } else {
        foreground_point().or(cursor)
    };
    let monitor = match point {
        Some(point) => app.monitor_from_point(point.x, point.y)?,
        None => None,
    };
    let monitor = if opening || prefs.window_position == "cursor" {
        monitor
    } else {
        window.current_monitor()?
    };
    if let Some(monitor) = monitor.or(app.primary_monitor()?) {
        let area = monitor.work_area();
        let (position, size) = layout(
            area.position,
            area.size,
            monitor.scale_factor(),
            CONTENT_HEIGHT.load(Ordering::Relaxed),
            &prefs,
            cursor,
        );
        if window.outer_position()? != position {
            window.set_position(position)?;
        }
        if window.outer_size()? != size {
            window.set_size(size)?;
        }
    }
    Ok(())
}

#[tauri::command]
pub fn set_launcher_height(window: tauri::WebviewWindow, height: u32) -> Result<(), LauncherError> {
    CONTENT_HEIGHT.store(height, Ordering::Relaxed);
    resize_current(window.app_handle())
        .map_err(|_| LauncherError::new("window_resize", "Could not resize the window."))
}

pub fn hide(app: &AppHandle) -> tauri::Result<()> {
    if !app
        .state::<FolderActivity>()
        .picking
        .load(Ordering::Acquire)
    {
        if let Some(window) = app.get_webview_window("main") {
            window.hide()?;
        }
    }
    Ok(())
}

pub fn toggle(app: &AppHandle) -> tauri::Result<()> {
    if let Some(window) = app.get_webview_window("main") {
        if window.is_visible()? {
            return hide(app);
        }
    }
    show(app)
}

pub fn hide_on_blur(window: tauri::Window) {
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, VK_LBUTTON};
    let app = window.app_handle();
    let activity = app.state::<FolderActivity>();
    if !crate::settings::current(app).hide_on_blur
        || activity.picking.load(Ordering::Acquire)
        || activity.busy.load(Ordering::Acquire)
        || activity.editor.load(Ordering::Acquire)
        || crate::tray::click_in_progress(app)
    {
        return;
    }
    // Let an Explorer drag reach this window before deciding whether focus was lost.
    let mouse_down = || unsafe { GetAsyncKeyState(i32::from(VK_LBUTTON)) < 0 };
    if mouse_down() {
        tauri::async_runtime::spawn_blocking(move || {
            while mouse_down() {
                if window.is_focused().unwrap_or(true) {
                    return;
                }
                std::thread::sleep(std::time::Duration::from_millis(40));
            }
            std::thread::sleep(std::time::Duration::from_millis(160));
            let app = window.app_handle();
            let activity = app.state::<FolderActivity>();
            if crate::settings::current(app).hide_on_blur
                && !activity.picking.load(Ordering::Acquire)
                && !activity.editor.load(Ordering::Acquire)
                && !activity.busy.load(Ordering::Acquire)
                && !window.is_focused().unwrap_or(true)
            {
                report(app, window.hide());
            }
        });
    } else if !window.is_focused().unwrap_or(true) {
        report(app, window.hide());
    }
}

#[tauri::command]
pub fn hide_launcher(app: AppHandle) -> Result<(), LauncherError> {
    hide(&app).map_err(|_| LauncherError::new("window_hide", "Could not hide the window."))
}

pub fn report(app: &AppHandle, result: tauri::Result<()>) {
    if let Err(error) = result {
        eprintln!("{error}");
        app.dialog()
            .message(crate::i18n::text(&crate::settings::current(app).language, "Could not change the QuickSpace window state."))
            .title("QuickSpace")
            .kind(MessageDialogKind::Error)
            .show(|_| {});
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn centers_in_work_area_at_each_dpi() {
        for scale in [1.0, 1.25, 1.5, 2.0] {
            let (pos, size) = layout(
                (-1920, 40).into(),
                (1920, 1040).into(),
                scale,
                360,
                &crate::models::Config::default().settings,
                None,
            );
            assert_eq!(size.width, (720.0 * scale) as u32);
            assert_eq!(size.height, (360.0 * scale) as u32);
            assert_eq!(2 * (pos.x + 1920) + size.width as i32, 1920);
            assert_eq!(2 * (pos.y - 40) + size.height as i32, 1040);
        }
    }

    #[test]
    fn top_and_cursor_positions_respect_work_area_and_user_limits() {
        let mut prefs = crate::models::Config::default().settings;
        prefs.window_width = 480;
        prefs.window_max_height = 300;
        prefs.window_position = "top".into();
        let bounds = layout(
            (-1280, -100).into(),
            (1280, 900).into(),
            1.5,
            700,
            &prefs,
            None,
        );
        assert_eq!(bounds, ((-1000, -76).into(), (720, 450).into()));
        prefs.window_position = "cursor".into();
        let bounds = layout(
            (-1280, -100).into(),
            (1280, 900).into(),
            1.5,
            700,
            &prefs,
            Some((-10.0, 790.0).into()),
        );
        assert_eq!(bounds, ((-720, 350).into(), (720, 450).into()));
    }

    #[test]
    fn fits_small_monitor() {
        let bounds = layout(
            (100, -500).into(),
            (600, 400).into(),
            2.0,
            600,
            &crate::models::Config::default().settings,
            None,
        );
        assert_eq!(bounds, ((100, -500).into(), (600, 400).into()));
    }
}

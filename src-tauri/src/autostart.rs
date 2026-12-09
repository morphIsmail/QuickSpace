use crate::LauncherError;
use auto_launch::{AutoLaunch, WindowsEnableMode};
use tauri::AppHandle;
use windows_registry::CURRENT_USER;

const RUN: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
const APPROVED: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run";
const ERROR: LauncherError = LauncherError::new(
    "autostart_failed",
    "Could not read or change Windows startup for the current user.",
);

fn name(app: &AppHandle) -> &str {
    if app.config().identifier == "app.quickspace.launcher" {
        "QuickSpace"
    } else {
        &app.config().identifier
    }
}

fn optional<T>(result: windows_registry::Result<T>) -> Result<Option<T>, LauncherError> {
    // windows-registry returns HRESULT_FROM_WIN32(ERROR_FILE_NOT_FOUND).
    const FILE_NOT_FOUND: i32 = 0x80070002_u32 as i32;
    match result {
        Ok(v) => Ok(Some(v)),
        Err(e) if e.code().0 == FILE_NOT_FOUND => Ok(None),
        Err(_) => Err(ERROR),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_registration_is_normal_on_first_launch() {
        let absent = format!(r"Software\QuickSpaceTest\{}", uuid::Uuid::new_v4());
        assert!(matches!(optional(CURRENT_USER.open(absent)), Ok(None)));
    }
}
pub fn enabled(app: &AppHandle) -> Result<bool, LauncherError> {
    let name = name(app);
    if optional(CURRENT_USER.open(RUN).and_then(|k| k.get_string(name)))?.is_none() {
        return Ok(false);
    }
    let approval = optional(CURRENT_USER.open(APPROVED).and_then(|k| k.get_value(name)))?;
    Ok(approval.is_none_or(|value| value.len() < 8 || value.iter().rev().take(8).all(|b| *b == 0)))
}

pub fn set(app: &AppHandle, enabled: bool) -> Result<(), LauncherError> {
    let name = name(app);
    if enabled {
        let path = std::env::current_exe().map_err(|_| ERROR)?;
        AutoLaunch::new(
            name,
            path.to_str().ok_or(ERROR)?,
            WindowsEnableMode::CurrentUser,
            &["--autostart"],
        )
        .enable()
        .map_err(|_| ERROR)
    } else {
        optional(
            CURRENT_USER
                .options()
                .write()
                .open(RUN)
                .and_then(|k| k.remove_value(name)),
        )?;
        Ok(())
    }
}

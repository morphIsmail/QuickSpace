use crate::{FolderActivity, LauncherError};
use std::{
    fs, io,
    mem::size_of,
    os::windows::ffi::OsStrExt,
    path::{Component, Path, Prefix},
    sync::atomic::{AtomicBool, Ordering},
};
use tauri::{Manager, WebviewWindow};
use tauri_plugin_dialog::DialogExt;
use windows_sys::{
    Win32::{
        System::Com::{
            COINIT_APARTMENTTHREADED, COINIT_DISABLE_OLE1DDE, CoInitializeEx, CoUninitialize,
        },
        UI::{
            Shell::{SEE_MASK_FLAG_NO_UI, SEE_MASK_NOASYNC, SHELLEXECUTEINFOW, ShellExecuteExW},
            WindowsAndMessaging::SW_SHOWNORMAL,
        },
    },
    w,
};

const INVALID: LauncherError = LauncherError::new(
    "invalid_path",
    "Choose a folder on a drive or network share.",
);
const OPEN_FAILED: LauncherError =
    LauncherError::new("open_failed", "Could not open the folder in File Explorer.");

pub fn validate_folder_path(path: &Path) -> Result<(), LauncherError> {
    let Some(Component::Prefix(prefix)) = path.components().next() else {
        return Err(INVALID);
    };
    if !matches!(prefix.kind(), Prefix::Disk(_) | Prefix::UNC(_, _))
        || !path.is_absolute()
        || path.as_os_str().encode_wide().any(|c| c == 0)
    {
        return Err(INVALID);
    }
    Ok(())
}

pub(crate) fn validate_folder(path: &Path) -> Result<(), LauncherError> {
    validate_folder_path(path)?;
    let metadata = fs::metadata(path).map_err(|error| match error.kind() {
        io::ErrorKind::PermissionDenied => {
            LauncherError::new("access_denied", "Access to this folder was denied.")
        }
        _ => LauncherError::new(
            "unavailable",
            "Folder unavailable. Check the path and drive or network connection.",
        ),
    })?;
    if !metadata.is_dir() {
        return Err(LauncherError::new(
            "not_directory",
            "The selected item must be a folder.",
        ));
    }
    Ok(())
}

pub(crate) fn open_folder(path: &Path) -> Result<(), LauncherError> {
    validate_folder(path)?;
    shell_open(path.as_os_str(), w!("explore"), OPEN_FAILED)
}

pub(crate) fn shell_open(
    target: &std::ffi::OsStr,
    verb: *const u16,
    error: LauncherError,
) -> Result<(), LauncherError> {
    let filename: Vec<u16> = target.encode_wide().chain(Some(0)).collect();
    let mut request = SHELLEXECUTEINFOW {
        cbSize: size_of::<SHELLEXECUTEINFOW>() as u32,
        fMask: SEE_MASK_NOASYNC | SEE_MASK_FLAG_NO_UI,
        lpVerb: verb,
        lpFile: filename.as_ptr(),
        nShow: SW_SHOWNORMAL,
        ..Default::default()
    };
    // ShellExecuteExW receives the directory as one UTF-16 field and no arguments.
    // The blocking worker owns this COM initialization and the buffer for the entire call.
    let opened = unsafe {
        if CoInitializeEx(
            std::ptr::null(),
            (COINIT_APARTMENTTHREADED | COINIT_DISABLE_OLE1DDE) as u32,
        ) < 0
        {
            return Err(error);
        }
        let opened = ShellExecuteExW(&mut request) != 0;
        CoUninitialize();
        opened
    };
    if opened { Ok(()) } else { Err(error) }
}

pub(crate) struct ResetFlag<'a>(pub(crate) &'a AtomicBool);

impl Drop for ResetFlag<'_> {
    fn drop(&mut self) {
        self.0.store(false, Ordering::Release);
    }
}

#[tauri::command]
pub async fn pick_card_path(
    window: WebviewWindow,
    executable: bool,
) -> Result<Option<String>, LauncherError> {
    let activity = window.state::<FolderActivity>();
    if activity.picking.swap(true, Ordering::AcqRel) {
        return Err(LauncherError::new(
            "busy",
            "A folder selection dialog is already open.",
        ));
    }
    let _picking = ResetFlag(&activity.picking);
    let dialog = window.dialog().file().set_parent(&window);
    let language = crate::settings::current(window.app_handle()).language;
    let picked = tauri::async_runtime::spawn_blocking(move || {
        if executable {
            dialog
                .set_title(crate::i18n::text(&language, "Choose a program"))
                .add_filter(crate::i18n::text(&language, "Windows programs"), &["exe"])
                .blocking_pick_file()
        } else {
            dialog.set_title(crate::i18n::text(&language, "Choose a folder")).blocking_pick_folder()
        }
    })
    .await
    .map_err(|_| LauncherError::new("dialog_failed", "Could not open the folder selection dialog."))?;
    picked
        .map(|file| {
            file.into_path()
                .map_err(|_| INVALID)?
                .into_os_string()
                .into_string()
                .map_err(|_| INVALID)
        })
        .transpose()
}

#[tauri::command]
pub async fn open_saved_folder(window: WebviewWindow, id: uuid::Uuid) -> Result<(), LauncherError> {
    let activity = window.state::<FolderActivity>();
    if activity.busy.swap(true, Ordering::AcqRel) {
        return Err(LauncherError::new(
            "busy",
            "A folder is already being opened.",
        ));
    }
    let _busy = ResetFlag(&activity.busy);
    let app = window.app_handle().clone();
    let hide = tauri::async_runtime::spawn_blocking(move || {
        let store = app.state::<crate::config::Store>();
        let (kind, path, hide) = store.saved_folder(id)?;
        kind.open(&path)?;
        store.record_open(id, &path)?;
        Ok::<_, LauncherError>(hide)
    })
    .await
    .map_err(|_| OPEN_FAILED)??;
    if hide {
        crate::window::hide_launcher(window.app_handle().clone())?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_non_filesystem_inputs_before_opening() {
        for path in [
            r"relative\folder",
            r"C:relative",
            "https://example.com",
            r"\\.\pipe\sample",
            r"\\?\GLOBALROOT\Device",
            "C:\\nul\0suffix",
        ] {
            assert_eq!(
                validate_folder(Path::new(path)).unwrap_err().code,
                "invalid_path"
            );
        }
    }

    #[test]
    fn accepts_directory_and_distinguishes_file_and_missing_path() {
        let project = Path::new(env!("CARGO_MANIFEST_DIR"));
        assert!(validate_folder(project).is_ok());
        assert_eq!(
            validate_folder(&project.join("Cargo.toml"))
                .unwrap_err()
                .code,
            "not_directory"
        );
        assert_eq!(
            validate_folder(&project.join("Cargo.toml").join("missing"))
                .unwrap_err()
                .code,
            "unavailable"
        );
    }
}

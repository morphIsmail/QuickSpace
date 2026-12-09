use std::{env, fs, path::PathBuf};
use windows_registry::LOCAL_MACHINE;

// Some Windows Sandbox images contain the machine runtime but have stale EdgeUpdate metadata.
pub fn locate_webview() {
    const OVERRIDE: &str = "WEBVIEW2_BROWSER_EXECUTABLE_FOLDER";
    if env::var_os(OVERRIDE).is_some() || tauri::webview_version().is_ok() {
        return;
    }
    let Ok(program_files) = LOCAL_MACHINE
        .open(r"SOFTWARE\Microsoft\Windows\CurrentVersion")
        .and_then(|key| key.get_string("ProgramFilesDir (x86)"))
    else {
        return;
    };
    let root = PathBuf::from(program_files).join(r"Microsoft\EdgeWebView\Application");
    let Ok(entries) = fs::read_dir(root) else {
        return;
    };
    let latest = entries
        .flatten()
        .filter_map(|entry| {
            let version = entry.file_name();
            let mut parts = version.to_str()?.split('.');
            let numbers = [
                parts.next()?.parse::<u32>().ok()?,
                parts.next()?.parse().ok()?,
                parts.next()?.parse().ok()?,
                parts.next()?.parse().ok()?,
            ];
            let dir = entry.path();
            (parts.next().is_none()
                && dir.join("msedgewebview2.exe").is_file()
                && dir.join("msedge.dll").is_file())
            .then_some((numbers, dir))
        })
        .max_by_key(|(version, _)| *version);
    if let Some((_, dir)) = latest {
        // Set only this process's loader path, before Tauri starts its worker threads.
        unsafe { env::set_var(OVERRIDE, dir) };
    }
}

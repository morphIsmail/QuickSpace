use crate::{LauncherError, cards::path_key, folders};
use serde::{Deserialize, Serialize};
use std::{
    ffi::OsStr,
    fs,
    path::{Component, Path, Prefix},
    process::Command,
};
use tauri::Url;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum TargetKind {
    #[default]
    Folder,
    Program,
    Website,
}

const BAD_PROGRAM: LauncherError = LauncherError::new(
    "invalid_program",
    "Enter the full path to a local .exe file.",
);
const BAD_URL: LauncherError =
    LauncherError::new("invalid_url", "Enter a website address starting with http:// or https://.");

fn website(value: &str) -> Result<Url, LauncherError> {
    let url = Url::parse(value).map_err(|_| BAD_URL)?;
    if !matches!(url.scheme(), "http" | "https")
        || !url.has_host()
        || !value
            .to_ascii_lowercase()
            .starts_with(&format!("{}://", url.scheme()))
        || value.contains('\\')
        || value.chars().any(char::is_control)
    {
        return Err(BAD_URL);
    }
    Ok(url)
}

impl TargetKind {
    pub fn is_folder(&self) -> bool {
        *self == Self::Folder
    }

    pub fn validate(self, value: &str) -> Result<(), LauncherError> {
        if self == Self::Website {
            return website(value).map(|_| ());
        }
        let path = Path::new(value);
        folders::validate_folder_path(path)?;
        if value
            .chars()
            .any(|c| c.is_control() || matches!(c, '<' | '>' | '"' | '|' | '?' | '*'))
            || path.components().any(
                |part| matches!(part, Component::Normal(s) if s.to_string_lossy().contains(':')),
            )
        {
            return Err(LauncherError::new(
                "invalid_path",
                "Check the characters in the path.",
            ));
        }
        if self == Self::Program
            && (!matches!(path.components().next(), Some(Component::Prefix(p)) if matches!(p.kind(), Prefix::Disk(_)))
                || !path
                    .extension()
                    .is_some_and(|ext| ext.eq_ignore_ascii_case("exe")))
        {
            return Err(BAD_PROGRAM);
        }
        Ok(())
    }

    pub fn key(self, value: &str) -> String {
        if self == Self::Website {
            return website(value)
                .map(String::from)
                .unwrap_or_else(|_| value.to_owned());
        }
        path_key(Path::new(value))
    }

    pub fn check(self, value: &str) -> Result<(), LauncherError> {
        match self {
            Self::Folder => folders::validate_folder(Path::new(value)),
            Self::Website => website(value).map(|_| ()),
            Self::Program => {
                self.validate(value)?;
                let file = fs::metadata(value)
                    .map_err(|_| LauncherError::new("unavailable", "The program file is unavailable."))?;
                if !file.is_file() {
                    return Err(BAD_PROGRAM);
                }
                Ok(())
            }
        }
    }

    pub fn open(self, value: &str) -> Result<(), LauncherError> {
        match self {
            Self::Folder => folders::open_folder(Path::new(value)),
            Self::Website => folders::shell_open(
                OsStr::new(website(value)?.as_str()),
                windows_sys::w!("open"),
                LauncherError::new("open_failed", "Could not open the website in the browser."),
            ),
            Self::Program => {
                self.check(value)?;
                let path = Path::new(value);
                Command::new(path)
                    .current_dir(path.parent().ok_or(BAD_PROGRAM)?)
                    .spawn()
                    .map(|_| ())
                    .map_err(|_| {
                        LauncherError::new("open_failed", "Could not start the program.")
                    })
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_web_addresses_and_absolute_local_executables() {
        for value in [
            "file:///C:/test.exe",
            "javascript:alert(1)",
            "https:example.org",
            "https://",
        ] {
            assert!(TargetKind::Website.validate(value).is_err());
        }
        assert!(
            TargetKind::Website
                .validate("https://example.org/A?q=1&b=2#top")
                .is_ok()
        );
        assert_ne!(
            TargetKind::Website.key("https://example.org/A"),
            TargetKind::Website.key("https://example.org/a")
        );
        for value in [
            r"relative.exe",
            r"C:\test.bat",
            r"C:\tool.exe --flag",
            r"\\server\tools\a.exe",
            r"C:\tool:x.exe",
        ] {
            assert!(TargetKind::Program.validate(value).is_err());
        }
        assert!(
            TargetKind::Program
                .validate(r"C:\Program Files\Редактор\edit.EXE")
                .is_ok()
        );
    }
}

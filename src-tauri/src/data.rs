use crate::{
    FolderActivity, LauncherError,
    config::{Store, encode, write_atomic},
    folders::{ResetFlag, open_folder},
    models::{Config, decode},
    settings,
};
use serde::Deserialize;
use std::{fs, sync::atomic::Ordering};
use tauri::{Manager, WebviewWindow};
use tauri_plugin_dialog::{DialogExt, MessageDialogButtons};

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DataAction {
    Export,
    Import,
    Reset,
    ClearCollection,
    OpenDirectory,
}
const FAILED: LauncherError = LauncherError::new(
    "data_failed",
    "Could not read or save the configuration file.",
);
fn confirm(window: &WebviewWindow, title: &str, text: String, accept: &str) -> bool {
    let lang = settings::current(window.app_handle()).language;
    window
        .dialog()
        .message(text)
        .parent(window)
        .title(crate::i18n::text(&lang, title))
        .buttons(MessageDialogButtons::OkCancelCustom(
            crate::i18n::text(&lang, accept).into(),
            crate::i18n::text(&lang, "Cancel").into(),
        ))
        .blocking_show()
}

#[tauri::command]
pub async fn data_action(window: WebviewWindow, action: DataAction) -> Result<bool, LauncherError> {
    tauri::async_runtime::spawn_blocking(move||{
        let app=window.app_handle();
        let activity=app.state::<FolderActivity>();
        if activity.picking.swap(true,Ordering::AcqRel) {return Err(LauncherError::new("busy","A system dialog is already open."));}
        let _guard=ResetFlag(&activity.picking);
        let store=app.state::<Store>();
        let language = settings::current(app).language;
        let t = |s: &'static str| crate::i18n::text(&language, s);
        let file=||window.dialog().file().set_parent(&window).add_filter(t("QuickSpace configuration"),&["json"]);
        match action {
            DataAction::Export=>{
                let Some(dest)=file().set_title(t("Export configuration")).set_file_name("QuickSpace.json").blocking_save_file() else{return Ok(false)};
                let path=dest.into_path().map_err(|_|FAILED)?;
                let dest=fs::canonicalize(&path).ok();
                if dest.is_some() && ["config.json","config.backup.json"].iter().any(|name| fs::canonicalize(store.dir.join(name)).ok()==dest) {
                    return Err(LauncherError::new("live_config","Choose a different file from the live configuration and its backup."));
                }
                write_atomic(&path,&encode(&store.snapshot()?.config)?)?;
            }
            DataAction::Import=>{
                let Some(source)=file().set_title(t("Import configuration")).blocking_pick_file() else{return Ok(false)};
                let next=decode(&fs::read(source.into_path().map_err(|_|FAILED)?).map_err(|_|FAILED)?)?;
                let before=store.backup_for_import()?;
                let auto=if next.settings.autostart{"enabled"}else{"disabled"};
                if !confirm(&window,"Replace the configuration?",t("Categories: {0}. Shortcuts: {1}. Windows startup: {2}. The current configuration has been backed up.").replace("{0}", &next.categories.len().to_string()).replace("{1}", &next.folders.len().to_string()).replace("{2}", t(auto)),"Replace") {return Ok(false);}
                settings::commit(app,true,true,|cfg|{
                    if encode(cfg)?!=before{return Err(LauncherError::new("config_changed","The collection changed during confirmation. Try importing again."));}
                    *cfg=next; Ok(())
                })?;
            }
            DataAction::Reset=>{
                if !confirm(&window,"Reset settings?",t("Default settings, including the keyboard shortcut, will be restored. Windows startup will be disabled. Categories, shortcuts and history will be kept.").into(),"Reset"){return Ok(false);}
                settings::commit(app,true,true,|cfg|{cfg.settings=Config::default().settings;Ok(())})?;
            }
            DataAction::ClearCollection=>{
                if !confirm(&window,"Clear the collection?",t("All categories and cards for folders, programs and websites will be removed from QuickSpace. A full JSON backup will be saved in the exports subfolder of your settings folder first. Files on disk will be kept.").into(),"Save backup and clear") {return Ok(false);}
                store.clear_collection()?;
            }
            DataAction::OpenDirectory=>open_folder(&store.dir)?,
        }
        Ok(true)
    }).await.map_err(|_|FAILED)?
}

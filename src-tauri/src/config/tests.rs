use super::*;
use serde_json::json;
use std::os::windows::fs::OpenOptionsExt;
use tempfile::tempdir;

const GOLD: &str = "#DCB264";

#[test]
fn clear_collection_requires_a_restorable_export() {
    let dir = tempdir().unwrap();
    let store = Store::new(dir.path().into());
    let category = store.add_category("Проекты".into(), GOLD.into()).unwrap();
    store.update(|cfg| {
        cfg.settings.show_favorites = true;
        cfg.settings.last_category_id = Some(crate::models::SelectedTab::Category(category));
        cfg.folders.push(serde_json::from_value(json!({"id":Uuid::new_v4(),"name":"Код","path":"C:\\Projects",
            "categoryId":category,"color":GOLD,"icon":"folder","order":0,"favorite":true,
            "createdAt":"2026-01-01T10:00:00Z","updatedAt":"2026-01-01T10:00:00Z","lastOpenedAt":null})).unwrap());
        Ok(())
    }).unwrap();
    let before = encode(&store.snapshot().unwrap().config).unwrap();
    let exports = dir.path().join("exports");
    fs::write(&exports, b"blocked").unwrap();
    assert!(store.clear_collection().is_err());
    assert_eq!(encode(&store.snapshot().unwrap().config).unwrap(), before);
    fs::remove_file(&exports).unwrap();
    store.clear_collection().unwrap();
    let cleared = Store::new(dir.path().into()).snapshot().unwrap().config;
    assert!(cleared.categories.is_empty() && cleared.folders.is_empty());
    assert!(cleared.settings.last_category_id.is_none() && cleared.settings.show_favorites);
    let file = fs::read_dir(exports).unwrap().next().unwrap().unwrap().path();
    let restored = decode(&fs::read(file).unwrap()).unwrap();
    assert_eq!(encode(&restored).unwrap(), before);
}

#[test]
fn import_backup_captures_current_state_before_confirmation() {
    let dir = tempdir().unwrap();
    let store = Store::new(dir.path().into());
    store.add_category("Работа".into(), GOLD.into()).unwrap();
    let before = fs::read(dir.path().join("config.json")).unwrap();
    assert_ne!(
        before,
        fs::read(dir.path().join("config.backup.json")).unwrap()
    );
    assert_eq!(store.backup_for_import().unwrap(), before);
    assert_eq!(
        fs::read(dir.path().join("config.backup.json")).unwrap(),
        before
    );
    assert_eq!(fs::read(dir.path().join("config.json")).unwrap(), before);
}

#[test]
fn category_edits_preserve_links_and_reject_stale_reorders() {
    let dir = tempdir().unwrap();
    let store = Store::new(dir.path().into());
    let a = store.add_category("A".into(), GOLD.into()).unwrap();
    let b = store.add_category("B".into(), GOLD.into()).unwrap();
    let folder_id = Uuid::new_v4();
    store.update(|cfg| {
        cfg.settings.last_category_id = Some(crate::models::SelectedTab::Category(a));
        cfg.folders.push(serde_json::from_value(json!({"id":folder_id,"name":"Обзор","path":"C:\\Windows",
            "categoryId":a,"color":GOLD,"icon":"folder","order":0,"favorite":true,
            "createdAt":"2026-01-01T10:00:00Z","updatedAt":"2026-01-01T10:00:00Z","lastOpenedAt":null})).unwrap());
        Ok(())
    }).unwrap();
    let apply = |edit: CategoryEdit| store.update(|cfg| edit.apply(cfg));
    apply(CategoryEdit::Update {
        id: a,
        name: " Проекты ".into(),
        color: "#123456".into(),
    })
    .unwrap();
    apply(CategoryEdit::Reorder { ids: vec![b, a] }).unwrap();
    for ids in [vec![a, a], vec![a], vec![b, Uuid::new_v4()]] {
        assert!(apply(CategoryEdit::Reorder { ids }).is_err());
    }
    let before = store.snapshot().unwrap().config;
    assert_eq!(before.categories[0].name, "Проекты");
    assert_eq!(before.categories[0].color, "#123456");
    assert_eq!(before.categories[0].order, 1);
    apply(CategoryEdit::Delete { id: a }).unwrap();
    let cfg = Store::new(dir.path().into()).snapshot().unwrap().config;
    assert_eq!(cfg.categories.len(), 1);
    assert_eq!(cfg.folders[0].id, folder_id);
    assert!(cfg.folders[0].favorite && cfg.folders[0].category_id.is_none());
    assert!(cfg.settings.last_category_id.is_none());
}

#[test]
fn first_start_and_restart_use_local_json() {
    let dir = tempdir().unwrap();
    let store = Store::new(dir.path().into());
    let initial = store.snapshot().unwrap();
    assert!(!initial.restored);
    assert!(!initial.config.settings.autostart);
    assert!(initial.config.categories.is_empty() && initial.config.folders.is_empty());
    let id = store.add_category(" Работа ".into(), GOLD.into()).unwrap();
    let reopened = Store::new(dir.path().into()).snapshot().unwrap().config;
    assert_eq!(reopened.categories[0].id, id);
    assert_eq!(reopened.categories[0].name, "Работа");
    let backup = fs::read(dir.path().join("config.backup.json")).unwrap();
    assert!(decode(&backup).unwrap().categories.is_empty());
}

#[test]
fn schema_dispatch_rejects_unversioned_old_and_future_files() {
    assert!(decode(&encode(&Config::default()).unwrap()).is_ok());
    assert_eq!(decode(b"{}").unwrap_err().code, "invalid_config");
    for version in [0_u64, 2, u32::MAX as u64 + 1] {
        let bytes = serde_json::to_vec(&json!({"schemaVersion":version})).unwrap();
        assert_eq!(decode(&bytes).unwrap_err().code, "unsupported_schema");
    }
}

#[test]
fn offline_folder_roundtrips_and_invalid_values_are_rejected() {
    let mut value = serde_json::to_value(Config::default()).unwrap();
    let category = Uuid::new_v4();
    value["categories"] = json!([{"id":category,"name":"Сеть","color":GOLD,"order":0}]);
    value["folders"] = json!([{"id":Uuid::new_v4(),"name":"Отчёты","path":r"\\offline\share\Отчёты",
        "categoryId":category,"color":GOLD,"icon":"folder","order":0,"favorite":true,
        "createdAt":"2026-01-01T10:00:00Z","updatedAt":"2026-01-01T10:00:00Z","lastOpenedAt":null}]);
    let config = decode(&serde_json::to_vec(&value).unwrap()).unwrap();
    assert_eq!(serde_json::to_value(config).unwrap(), value);
    for (pointer, invalid) in [
        ("/folders/0/id", json!(category)),
        ("/folders/0/createdAt", json!("yesterday")),
        ("/folders/0/categoryId", json!(Uuid::new_v4())),
        ("/folders/0/icon", json!("unknown")),
        ("/folders/0/path", json!("relative")),
        ("/categories/0/name", json!("  ")),
        ("/categories/0/color", json!("red")),
        ("/settings/backgroundOpacity", json!(101)),
        ("/settings/windowWidth", json!(0)),
        ("/settings/lastCategoryId", json!(Uuid::new_v4())),
    ] {
        let mut bad = value.clone();
        *bad.pointer_mut(pointer).unwrap() = invalid;
        assert!(
            decode(&serde_json::to_vec(&bad).unwrap()).is_err(),
            "{pointer}"
        );
    }
}

#[test]
fn damaged_primary_is_preserved_and_restored_from_last_good_backup() {
    let dir = tempdir().unwrap();
    let store = Store::new(dir.path().into());
    let first = store.add_category("Первая".into(), GOLD.into()).unwrap();
    store.add_category("Вторая".into(), GOLD.into()).unwrap();
    let main = dir.path().join("config.json");
    fs::write(&main, b"broken\xff").unwrap();
    let result = store.snapshot().unwrap();
    assert!(result.restored);
    assert_eq!(result.config.categories.len(), 1);
    assert_eq!(result.config.categories[0].id, first);
    let saved = fs::read_dir(dir.path())
        .unwrap()
        .flatten()
        .find(|f| {
            f.file_name()
                .to_string_lossy()
                .starts_with("config.corrupt-")
        })
        .unwrap();
    assert_eq!(fs::read(saved.path()).unwrap(), b"broken\xff");
    fs::remove_file(main).unwrap();
    assert!(store.snapshot().unwrap().restored);
}

#[test]
fn unsupported_versions_and_double_corruption_do_not_replace_files() {
    let dir = tempdir().unwrap();
    let store = Store::new(dir.path().into());
    let main = dir.path().join("config.json");
    let backup = dir.path().join("config.backup.json");
    let valid = encode(&Config::default()).unwrap();
    let future = br#"{"schemaVersion":2,"newFields":[]}"#;
    for (a, b) in [
        (future.as_slice(), valid.as_slice()),
        (valid.as_slice(), future.as_slice()),
        (b"broken".as_slice(), b"bad".as_slice()),
    ] {
        fs::write(&main, a).unwrap();
        fs::write(&backup, b).unwrap();
        assert!(store.add_category("Категория".into(), GOLD.into()).is_err());
        assert_eq!(fs::read(&main).unwrap(), a);
        assert_eq!(fs::read(&backup).unwrap(), b);
    }
}

#[test]
fn failed_replace_keeps_committed_state_and_can_be_retried() {
    let dir = tempdir().unwrap();
    let store = Store::new(dir.path().into());
    store.snapshot().unwrap();
    let main = dir.path().join("config.json");
    let bytes = fs::read(&main).unwrap();
    let locked = fs::OpenOptions::new()
        .read(true)
        .share_mode(1)
        .open(&main)
        .unwrap();
    assert_eq!(
        store
            .add_category("Работа".into(), GOLD.into())
            .unwrap_err()
            .code,
        "config_io"
    );
    assert_eq!(fs::read(&main).unwrap(), bytes);
    drop(locked);
    assert!(store.add_category("Работа".into(), GOLD.into()).is_ok());
    assert_eq!(store.snapshot().unwrap().config.categories.len(), 1);
}

#[test]
fn concurrent_edits_survive_restart_and_invalid_mutation_is_not_saved() {
    let dir = tempdir().unwrap();
    let store = Store::new(dir.path().into());
    std::thread::scope(|scope| {
        for i in 0..12 {
            let store = &store;
            scope.spawn(move || store.add_category(i.to_string(), GOLD.into()).unwrap());
        }
    });
    let main = dir.path().join("config.json");
    let bytes = fs::read(&main).unwrap();
    assert!(store.add_category(" ".into(), GOLD.into()).is_err());
    assert_eq!(fs::read(&main).unwrap(), bytes);
    let reopened = Store::new(dir.path().into()).snapshot().unwrap();
    assert_eq!(reopened.config.categories.len(), 12);
    for (order, c) in reopened.config.categories.iter().enumerate() {
        assert_eq!(c.order as usize, order);
    }
}

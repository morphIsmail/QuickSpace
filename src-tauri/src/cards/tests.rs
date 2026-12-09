use super::*;
use crate::models::decode;
use std::fs;

fn fields(path: &Path) -> CardFields {
    CardFields {
        kind: TargetKind::Folder,
        name: " Карточка ".into(),
        path: path.display().to_string(),
        category_id: None,
        icon: "folder".into(),
        color: "#DCB264".into(),
    }
}

#[test]
fn crud_and_confirmations_preserve_files() {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::new(dir.path().join("store"));
    let file = dir.path().join("проверка.txt");
    fs::write(&file, b"keep").unwrap();
    let id = store
        .save_card(None, fields(dir.path()), Confirmations::default())
        .unwrap();
    let read = || decode(&fs::read(dir.path().join("store/config.json")).unwrap()).unwrap();
    let created = read().folders[0].created_at;
    let alias = dir.path().join(".").join("store").join("..");
    assert_eq!(
        store
            .save_card(None, fields(&alias), Confirmations::default())
            .unwrap_err()
            .code,
        "duplicate"
    );
    store
        .save_card(
            None,
            fields(dir.path()),
            Confirmations {
                duplicate: true,
                unavailable: false,
            },
        )
        .unwrap();
    assert_eq!(
        store
            .save_card(
                None,
                fields(&file),
                Confirmations {
                    duplicate: true,
                    unavailable: true
                }
            )
            .unwrap_err()
            .code,
        "not_directory"
    );
    let missing = dir.path().join("отключена");
    let mut edit = fields(&missing);
    edit.name = "Новая".into();
    assert_eq!(
        store
            .save_card(Some(id), fields(&missing), Confirmations::default())
            .unwrap_err()
            .code,
        "unavailable"
    );
    store
        .save_card(
            Some(id),
            edit,
            Confirmations {
                unavailable: true,
                duplicate: false,
            },
        )
        .unwrap();
    let saved = read();
    assert_eq!(saved.folders[0].id, id);
    assert_eq!(saved.folders[0].name, "Новая");
    assert_eq!(saved.folders[0].created_at, created);
    assert_eq!(saved.folders[0].path, missing.display().to_string());
    store
        .update(|cfg| CardChange::Delete { id }.apply(cfg))
        .unwrap();
    assert_eq!(read().folders.len(), 1);
    assert_eq!(fs::read(file).unwrap(), b"keep");
    assert!(!missing.exists());
}

#[test]
fn reorders_only_selected_slots_and_rejects_stale_input() {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::new(dir.path().join("store"));
    let cat = Uuid::new_v4();
    store
        .update(|cfg| {
            cfg.categories.push(crate::models::Category {
                id: cat,
                name: "Работа".into(),
                color: "#ffffff".into(),
                order: 0,
            });
            Ok(())
        })
        .unwrap();
    let ids: Vec<_> = (0..3)
        .map(|_| {
            store
                .save_card(
                    None,
                    fields(dir.path()),
                    Confirmations {
                        duplicate: true,
                        unavailable: false,
                    },
                )
                .unwrap()
        })
        .collect();
    for &i in &[0, 2] {
        store
            .update(|cfg| {
                CardChange::Move {
                    id: ids[i],
                    category_id: Some(cat),
                }
                .apply(cfg)
            })
            .unwrap();
    }
    let reorder = |seq| {
        store.update(|cfg| {
            CardChange::Reorder {
                category_id: Some(cat),
                ids: seq,
            }
            .apply(cfg)
        })
    };
    reorder(vec![ids[2], ids[0]]).unwrap();
    assert!(reorder(vec![ids[2], ids[2]]).is_err());
    assert!(reorder(vec![ids[1], ids[0]]).is_err());
    let saved = decode(&fs::read(dir.path().join("store/config.json")).unwrap()).unwrap();
    assert_eq!(
        saved.folders.iter().map(|f| f.order).collect::<Vec<_>>(),
        [2, 1, 0]
    );
}

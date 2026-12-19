//! Obličeje osob na fotkách (syntetická data).

use atavia_core::media::NewMedia;
use atavia_core::media::faces::FaceRect;
use atavia_core::{Name, NameKind, PersonData, Sex, Store};

fn person(given: &str) -> PersonData {
    PersonData {
        sex: Some(Sex::Female),
        living: true,
        names: vec![Name {
            given: given.into(),
            surname: "Obličejová".into(),
            kind: NameKind::Primary,
            ..Default::default()
        }],
        ..Default::default()
    }
}

fn temp(name: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("atavia-faces-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn tag_faces_with_undo() {
    let dir = temp("tag");
    let jpg = dir.join("svatba.jpg");
    std::fs::write(&jpg, b"\xFF\xD8\xFF syntetika").unwrap();
    let mut s = Store::in_memory().unwrap();
    let anna = s.create_person(&person("Anna")).unwrap();
    let eva = s.create_person(&person("Eva")).unwrap();
    let ids = s
        .add_media(
            Some(anna),
            &[NewMedia {
                path: jpg.to_string_lossy().into_owned(),
                ..Default::default()
            }],
        )
        .unwrap();
    let photo = ids[0];
    assert!(s.media_faces(photo).unwrap().is_empty());

    // označení Evy fotku Evě zároveň přiřadí
    let r = FaceRect {
        x: 0.6,
        y: 0.2,
        w: 0.1,
        h: 0.15,
    };
    s.set_media_face(photo, eva, Some(r)).unwrap();
    assert!(s.history_state().undo.unwrap().contains("Eva Obličejová"));
    assert_eq!(s.person_media(eva).unwrap().len(), 1);
    // obdélník přes okraj se ořízne do obrázku
    s.set_media_face(
        photo,
        anna,
        Some(FaceRect {
            x: -0.05,
            y: 0.1,
            w: 0.2,
            h: 0.2,
        }),
    )
    .unwrap();
    let faces = s.media_faces(photo).unwrap();
    assert_eq!(
        faces.iter().map(|f| f.person.id).collect::<Vec<_>>(),
        vec![anna, eva]
    );
    assert_eq!(faces[0].rect.x, 0.0);
    assert!((faces[0].rect.w - 0.15).abs() < 1e-9);
    assert_eq!(faces[1].rect, r);

    // zrušení označení nechá fotku přiřazenou
    s.set_media_face(photo, eva, None).unwrap();
    assert_eq!(s.media_faces(photo).unwrap().len(), 1);
    assert_eq!(s.person_media(eva).unwrap().len(), 1);
    s.undo().unwrap();
    assert_eq!(s.media_faces(photo).unwrap().len(), 2);
    s.undo().unwrap();
    s.undo().unwrap();
    assert!(s.media_faces(photo).unwrap().is_empty());
    assert!(s.person_media(eva).unwrap().is_empty());
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn migrates_from_version_6() {
    let dir = temp("migrate");
    let path = dir.join("v6.atavia");
    {
        let mut s = Store::open(&path).unwrap();
        s.create_person(&person("Anna")).unwrap();
        s.save_as(&path).unwrap();
    }
    {
        let conn = rusqlite::Connection::open(&path).unwrap();
        conn.execute_batch(
            "ALTER TABLE media_link DROP COLUMN face_x; ALTER TABLE media_link DROP COLUMN face_y;
             ALTER TABLE media_link DROP COLUMN face_w; ALTER TABLE media_link DROP COLUMN face_h;",
        )
        .unwrap();
        conn.pragma_update(None, "user_version", 6).unwrap();
    }
    let s = Store::open(&path).unwrap();
    let version: i64 = rusqlite::Connection::open(&path)
        .unwrap()
        .pragma_query_value(None, "user_version", |r| r.get(0))
        .unwrap();
    assert_eq!(version, atavia_core::store::SCHEMA_VERSION);
    assert!(s.media_faces(1).unwrap().is_empty());
    drop(s);
    let _ = std::fs::remove_dir_all(dir);
}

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

/// Kreslený obličej (syntetická data): ovál, oči, obočí, nos, ústa a vlasy.
fn cartoon_face(w: usize, h: usize, cx: f64, cy: f64, r: f64) -> Vec<u8> {
    let mut img = vec![0u8; w * h * 4];
    let fill = |img: &mut Vec<u8>, inside: &dyn Fn(f64, f64) -> bool, rgb: [u8; 3]| {
        for y in 0..h {
            for x in 0..w {
                if inside(x as f64 + 0.5, y as f64 + 0.5) {
                    img[(y * w + x) * 4..][..4].copy_from_slice(&[rgb[0], rgb[1], rgb[2], 255]);
                }
            }
        }
    };
    let ellipse = |ex: f64, ey: f64, rx: f64, ry: f64| {
        move |x: f64, y: f64| ((x - ex) / rx).powi(2) + ((y - ey) / ry).powi(2) <= 1.0
    };
    fill(&mut img, &|_, _| true, [90, 110, 140]);
    fill(&mut img, &ellipse(cx, cy, 0.8 * r, r), [224, 180, 150]);
    let hair = ellipse(cx, cy - 0.675 * r, 0.85 * r, 0.475 * r);
    fill(
        &mut img,
        &|x, y| y <= cy - 0.675 * r && hair(x, y),
        [60, 40, 25],
    );
    for side in [-1.0, 1.0] {
        let ex = cx + side * 0.367 * r;
        fill(
            &mut img,
            &ellipse(ex, cy - 0.283 * r, 0.167 * r, 0.083 * r),
            [255, 255, 255],
        );
        fill(
            &mut img,
            &ellipse(ex, cy - 0.283 * r, 0.083 * r, 0.067 * r),
            [40, 30, 20],
        );
        fill(
            &mut img,
            &|x, y| (x - ex).abs() <= 0.2 * r && (y - (cy - 0.533 * r)).abs() <= 0.025 * r,
            [60, 40, 30],
        );
    }
    fill(
        &mut img,
        &|x, y| {
            let t = (y - (cy - 0.167 * r)) / (0.367 * r);
            (0.0..=1.0).contains(&t) && (x - cx).abs() <= 0.117 * r * t
        },
        [200, 150, 125],
    );
    let mouth = ellipse(cx, cy + 0.442 * r, 0.333 * r, 0.192 * r);
    fill(
        &mut img,
        &|x, y| y >= cy + 0.442 * r && mouth(x, y),
        [150, 60, 60],
    );
    img
}

#[test]
fn detects_drawn_face() {
    use atavia_core::media::face_detect::detect_faces;
    let (w, h) = (320, 240);
    let img = cartoon_face(w, h, 160.0, 120.0, 60.0);
    let faces = detect_faces(&img, w as u32, h as u32).unwrap();
    assert_eq!(faces.len(), 1, "{faces:?}");
    let r = faces[0].rect;
    // obličej je uprostřed: x 0,35–0,65, y 0,25–0,75
    assert!((r.x + r.w / 2.0 - 0.5).abs() < 0.05, "{r:?}");
    assert!((r.y + r.h / 2.0 - 0.5).abs() < 0.08, "{r:?}");
    assert!(r.w > 0.2 && r.w < 0.45 && r.h > 0.35 && r.h < 0.65, "{r:?}");
    // prázdný obrázek obličej nemá
    let empty = vec![128u8; w * h * 4];
    assert!(detect_faces(&empty, w as u32, h as u32).unwrap().is_empty());
}

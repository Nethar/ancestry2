//! Prameny, citace a osoby v roli u události.

use ancestry_core::{Name, NameKind, Sex, Store};

fn temp_dir(name: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir().join(format!("ancestry-sources-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn name(given: &str, surname: &str) -> Name {
    Name {
        kind: NameKind::Primary,
        given: given.into(),
        surname: surname.into(),
        prefix_title: String::new(),
        suffix_title: String::new(),
    }
}

fn tables(path: &std::path::Path) -> (i64, bool, bool, bool) {
    let conn = rusqlite::Connection::open(path).unwrap();
    let version: i64 = conn
        .pragma_query_value(None, "user_version", |r| r.get(0))
        .unwrap();
    let has = |t: &str| -> bool {
        conn.query_row(
            "SELECT count(*) FROM sqlite_master WHERE type = 'table' AND name = ?1",
            [t],
            |r| r.get::<_, i64>(0),
        )
        .unwrap()
            > 0
    };
    let person_col = conn
        .prepare("SELECT person_id FROM event_detail LIMIT 0")
        .is_ok();
    (version, has("source"), has("citation"), person_col)
}

/// Soubor verze 3 se při otevření převede: přibudou prameny, citace
/// a odkaz na osobu u doplňujících údajů události. Údaje zůstanou.
#[test]
fn version_3_file_gets_sources() {
    let dir = temp_dir("migrate");
    let path = dir.join("v3.ancestry");
    let id = {
        let mut s = Store::open(&path).unwrap();
        let id = s
            .add_person(Sex::Male, &[name("Jan", "Novák")], false)
            .unwrap();
        s.save_as(&path).unwrap();
        id
    };
    {
        let conn = rusqlite::Connection::open(&path).unwrap();
        conn.execute_batch(
            "DROP TABLE citation; DROP TABLE source;
             DROP INDEX event_detail_person;
             ALTER TABLE event_detail DROP COLUMN person_id;",
        )
        .unwrap();
        conn.pragma_update(None, "user_version", 3).unwrap();
    }
    assert_eq!(tables(&path), (3, false, false, false));
    let s = Store::open(&path).unwrap();
    assert_eq!(s.person(id).unwrap().unwrap().names[0].given, "Jan");
    drop(s);
    assert_eq!(
        tables(&path),
        (ancestry_core::store::SCHEMA_VERSION, true, true, true)
    );
    std::fs::remove_dir_all(dir).ok();
}

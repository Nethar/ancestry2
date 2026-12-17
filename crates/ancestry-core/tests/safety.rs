//! Bezpečnost ukládání: pád uprostřed zápisu, přerušené „Uložit jako“ (plný
//! disk), uříznutý soubor a obnovení ze záloh. Data jsou syntetická.

use std::path::{Path, PathBuf};

use ancestry_core::safety::{Backups, verify_file, write_atomic};
use ancestry_core::{Name, NameKind, PersonData, Sex, Store, StoreError};

struct TempDir(PathBuf);
impl TempDir {
    fn new(name: &str) -> Self {
        let dir =
            std::env::temp_dir().join(format!("ancestry-safety-{name}-{}", std::process::id()));
        std::fs::remove_dir_all(&dir).ok();
        std::fs::create_dir_all(&dir).unwrap();
        TempDir(dir)
    }
    fn path(&self, name: &str) -> PathBuf {
        self.0.join(name)
    }
}
impl Drop for TempDir {
    fn drop(&mut self) {
        std::fs::remove_dir_all(&self.0).ok();
    }
}

fn person(given: &str) -> PersonData {
    PersonData {
        sex: Some(Sex::Male),
        living: true,
        names: vec![Name {
            given: given.into(),
            surname: "Bezpečný".into(),
            kind: NameKind::Primary,
            ..Default::default()
        }],
        ..Default::default()
    }
}

fn tree_with(path: &Path, people: usize) {
    let mut s = Store::open(path).unwrap();
    for i in 0..people {
        s.create_person(&person(&format!("Osoba{i}"))).unwrap();
    }
}

fn count(path: &Path) -> i64 {
    Store::open(path).unwrap().stats().unwrap().people
}

#[test]
fn crash_in_the_middle_of_a_write_rolls_back() {
    let dir = TempDir::new("crash");
    let path = dir.path("strom.ancestry");
    tree_with(&path, 50);

    // Rozepsaná úprava: malá mezipaměť donutí SQLite zapisovat do souboru
    // ještě před dokončením. Kopie souboru a žurnálu v tu chvíli = stav disku při pádu.
    let crash_db = dir.path("pad.ancestry");
    {
        let conn = rusqlite::Connection::open(&path).unwrap();
        conn.pragma_update(None, "cache_size", 1).unwrap();
        conn.execute_batch("BEGIN").unwrap();
        for i in 0..2000 {
            conn.execute(
                "INSERT INTO person (sex, living, legacy_id) VALUES ('M', 1, ?1)",
                [format!("nedokončeno {i} {}", "x".repeat(200))],
            )
            .unwrap();
        }
        let journal = PathBuf::from(format!("{}-journal", path.display()));
        assert!(journal.exists(), "žurnál musí během zápisu existovat");
        std::fs::copy(&path, &crash_db).unwrap();
        std::fs::copy(&journal, format!("{}-journal", crash_db.display())).unwrap();
        // spojení zanikne bez potvrzení (jako pád programu)
    }
    // po „pádu“ se soubor otevře v posledním dokončeném stavu
    assert_eq!(count(&crash_db), 50);
    verify_file(&crash_db).unwrap();
    assert_eq!(count(&path), 50);
}

#[test]
fn interrupted_save_as_keeps_the_old_file() {
    let dir = TempDir::new("save");
    let target = dir.path("cil.ancestry");
    tree_with(&target, 10);

    // zápis selže v půlce (např. plný disk): cíl zůstane, dočasný soubor zmizí
    let err = write_atomic(&target, |tmp| {
        std::fs::write(tmp, b"SQLite format 3\0 jen kus")?;
        Err(StoreError::Io(std::io::Error::other("disk je plný")))
    });
    assert!(err.is_err());
    assert_eq!(count(&target), 10);
    let leftovers: Vec<_> = std::fs::read_dir(&dir.0)
        .unwrap()
        .flatten()
        .filter(|e| e.file_name().to_string_lossy().ends_with(".tmp"))
        .collect();
    assert!(leftovers.is_empty(), "zůstal dočasný soubor");

    // povedené uložení cíl nahradí celé
    let mut other = Store::in_memory().unwrap();
    for i in 0..3 {
        other.create_person(&person(&format!("Nový{i}"))).unwrap();
    }
    other.save_as(&target).unwrap();
    assert_eq!(count(&target), 3);
}

#[test]
fn damaged_file_is_detected_and_restored_from_backup() {
    let dir = TempDir::new("restore");
    let path = dir.path("rodina.ancestry");
    tree_with(&path, 40);
    let backups = Backups::new(&dir.path("zalohy"), &path);
    let store = Store::open(&path).unwrap();
    let first = backups.create(&store, 10, 30).unwrap();
    verify_file(&first).unwrap();
    drop(store);

    // uříznutý soubor (přerušené kopírování, vadný disk)
    let bytes = std::fs::read(&path).unwrap();
    std::fs::write(&path, &bytes[..bytes.len() / 3]).unwrap();
    assert!(Store::open(&path).is_err());
    assert!(verify_file(&path).is_err());

    // přepsané stránky uprostřed souboru
    let mut garbled = bytes.clone();
    for b in garbled.iter_mut().skip(4096).take(8192) {
        *b = 0xA5;
    }
    std::fs::write(&path, &garbled).unwrap();
    assert!(
        Store::open(&path).and_then(|s| s.stats()).is_err() || verify_file(&path).is_err(),
        "poškození musí být poznat"
    );

    let list = backups.list();
    assert_eq!(list.len(), 1);
    backups
        .restore(Path::new(&list[0].path), &path, None)
        .unwrap();
    assert_eq!(count(&path), 40);
    // poškozený soubor je odložený mezi zálohami, nic se nemaže
    let aside = std::fs::read_dir(backups.dir())
        .unwrap()
        .flatten()
        .any(|e| e.file_name().to_string_lossy().contains("před obnovením"));
    assert!(aside);
    // odložený stav je v seznamu záloh, takže se obnovení dá vrátit
    let list = backups.list();
    assert_eq!(list.len(), 2, "{list:?}");
    assert_eq!(list.iter().filter(|b| b.before_restore).count(), 1);
}

#[test]
fn backups_rotate() {
    let dir = TempDir::new("rotate");
    let path = dir.path("rodina.ancestry");
    tree_with(&path, 5);
    let store = Store::open(&path).unwrap();
    let backups = Backups::new(&dir.path("zalohy"), &path);
    // zálohy ze dřívějších dnů (jména podle času pořízení)
    std::fs::create_dir_all(backups.dir()).unwrap();
    for day in 1..=9 {
        for hour in [8, 12, 18] {
            let p = backups
                .dir()
                .join(format!("rodina 2026-11-0{day} {hour:02}-00-00.ancestry"));
            store.save_as(&p).unwrap();
        }
    }
    // stav odložený před obnovením (název v jazyce programu) se rotací nemaže
    let aside = backups
        .dir()
        .join("rodina before restore 2026-10-01 08-00-00.ancestry");
    store.save_as(&aside).unwrap();
    backups.create(&store, 3, 5).unwrap();
    assert!(aside.exists(), "odložený stav zůstane");
    let list: Vec<_> = backups
        .list()
        .into_iter()
        .filter(|b| !b.before_restore)
        .collect();
    assert_eq!(
        backups.list().iter().filter(|b| b.before_restore).count(),
        1
    );
    // 3 nejnovější + nejnovější z dalších dnů, celkem nejvýš 5 dnů
    let days: std::collections::BTreeSet<_> =
        list.iter().map(|b| b.created[..10].to_string()).collect();
    assert!(list.len() <= 3 + 5, "{list:?}");
    assert!(days.len() <= 5, "{days:?}");
    assert!(list[0].created.starts_with("20"));
    // jiný rodokmen se stejným jménem z jiné složky má vlastní zálohy
    let other = Backups::new(
        &dir.path("zalohy"),
        &dir.path("jinde").join("rodina.ancestry"),
    );
    assert_ne!(other.dir(), backups.dir());
}

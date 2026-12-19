//! GEDCOM: portrét z programů, které hlavní fotku neoznačují (_PRIM), třeba Gramps.
//! Data jsou syntetická, soubory vznikají v kódu.

use atavia_core::gedcom::{self, GedcomImportOptions};

fn file(source: &str) -> String {
    format!(
        "0 HEAD
1 SOUR {source}
1 GEDC
2 VERS 5.5.1
1 CHAR UTF-8
0 @I1@ INDI
1 NAME Jan /Novák/
1 OBJE @O1@
1 OBJE @O2@
1 OBJE @O3@
0 @O1@ OBJE
1 FILE listina.pdf
2 FORM pdf
0 @O2@ OBJE
1 FILE jan.jpg
2 FORM jpg
0 @O3@ OBJE
1 FILE svatba.jpg
2 FORM jpg
0 TRLR
"
    )
}

fn import(source: &str) -> atavia_core::PersonCard {
    let dir = std::env::temp_dir().join(format!("atavia-portrait-{source}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("listina.pdf"), b"%PDF-1.4 listina").unwrap();
    std::fs::write(dir.join("jan.jpg"), b"\xFF\xD8\xFFjan").unwrap();
    std::fs::write(dir.join("svatba.jpg"), b"\xFF\xD8\xFFsvatba").unwrap();
    let path = dir.join("rodina.ged");
    std::fs::write(&path, file(source)).unwrap();
    let (store, _) = gedcom::import_file(&path, &GedcomImportOptions::default()).unwrap();
    let id = store.person_ids().unwrap()[0];
    let card = store.person_card(id).unwrap().unwrap();
    std::fs::remove_dir_all(dir).ok();
    card
}

/// Bez _PRIM je portrétem první fotka (ne dokument), ostatní soubory zůstanou u osoby.
#[test]
fn first_photo_becomes_portrait() {
    let card = import("GRAMPS");
    let portrait = card.person.portrait.expect("portrét");
    let titles: Vec<&str> = card.media.iter().map(|m| m.title.as_str()).collect();
    assert_eq!(card.media.len(), 2, "{titles:?}");
    assert!(card.media.iter().all(|m| m.id != portrait));
}

/// Soubor z Atavie označuje portrét vždy; osoba bez _PRIM portrét nemá.
#[test]
fn atavia_file_keeps_no_portrait() {
    let card = import("ATAVIA");
    assert!(card.person.portrait.is_none());
    assert_eq!(card.media.len(), 3);
}

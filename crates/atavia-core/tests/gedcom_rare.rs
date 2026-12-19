//! GEDCOM: vzácnější zápisy jiných programů se při importu neztratí.
//! Kmotr a jiné vztahy přímo u osoby (ASSO), bydliště, sčítání a údaj u rodiny,
//! fotky u rodiny a její události. Data jsou syntetická, soubory vznikají v kódu.

use atavia_core::Store;
use atavia_core::gedcom::{self, GedcomImportOptions};

const FILE: &str = "0 HEAD
1 GEDC
2 VERS 5.5.1
1 CHAR UTF-8
0 @I1@ INDI
1 NAME Jan /Novák/
1 SEX M
1 FAMS @F1@
1 ASSO @I4@
2 RELA Guardian
0 @I2@ INDI
1 NAME Marie /Nováková/
1 SEX F
1 FAMS @F1@
0 @I3@ INDI
1 NAME Josef /Novák/
1 SEX M
1 ASSO @I4@
2 RELA Godparent
1 BAPM
2 DATE 2 MAR 1901
1 FAMC @F1@
0 @I4@ INDI
1 NAME Karel /Dvořák/
1 SEX M
0 @F1@ FAM
1 HUSB @I1@
1 WIFE @I2@
1 CHIL @I3@
1 MARR
2 DATE 1900
2 OBJE @O1@
1 RESI
2 DATE 1910
2 PLAC Kostelec
1 CENS
2 DATE 1921
2 PLAC Brno
1 FACT čp. 12
2 TYPE Usedlost
1 OBJE @O2@
0 @O1@ OBJE
1 FILE svatba.jpg
2 FORM jpg
0 @O2@ OBJE
1 FILE rodina.jpg
2 FORM jpg
0 TRLR
";

fn person(s: &Store, given: &str) -> atavia_core::PersonCard {
    let p = s
        .person_summaries()
        .unwrap()
        .into_iter()
        .find(|p| p.given == given)
        .unwrap();
    s.person_card(p.id).unwrap().unwrap()
}

#[test]
fn rare_records_are_kept() {
    let dir = std::env::temp_dir().join(format!("atavia-rare-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("svatba.jpg"), b"\xFF\xD8\xFFsvatba").unwrap();
    std::fs::write(dir.join("rodina.jpg"), b"\xFF\xD8\xFFrodina").unwrap();
    let path = dir.join("rodina.ged");
    std::fs::write(&path, FILE).unwrap();
    let (store, report) = gedcom::import_file(&path, &GedcomImportOptions::default()).unwrap();
    assert!(report.warnings.is_empty(), "{:?}", report.warnings);

    // kmotr u osoby se připojí ke křtu a propojí s osobou
    let josef = person(&store, "Josef");
    let karel = person(&store, "Karel");
    let bapt = josef.events.iter().find(|e| e.kind == "baptism").unwrap();
    let godp = bapt.details.iter().find(|d| d.kind == "godparent").unwrap();
    assert_eq!(godp.value, "Karel Dvořák");
    assert_eq!(godp.person, Some(karel.person.id));

    // jiný vztah do poznámky
    let jan = person(&store, "Jan");
    assert!(
        jan.notes
            .iter()
            .any(|n| n.text.contains("Guardian: Karel Dvořák")),
        "{:?}",
        jan.notes
    );

    // bydliště, sčítání, údaj a fotky rodiny u obou partnerů
    for p in [&jan, &person(&store, "Marie")] {
        let kinds: Vec<&str> = p.events.iter().map(|e| e.kind.as_str()).collect();
        assert!(kinds.contains(&"residence"), "{kinds:?}");
        assert!(kinds.contains(&"census"), "{kinds:?}");
        let resi = p.events.iter().find(|e| e.kind == "residence").unwrap();
        assert_eq!(resi.place, "Kostelec");
        assert!(p.notes.iter().any(|n| n.text.contains("Usedlost: čp. 12")));
        assert_eq!(p.media.len(), 2, "fotka svatby i rodiny");
    }
    std::fs::remove_dir_all(dir).ok();
}

/// Volba „jen odkazy“ u balíčku GEDZIP fotky stejně vloží, na disku totiž nejsou.
#[test]
fn gedzip_ignores_links_only() {
    let dir = std::env::temp_dir().join(format!("atavia-rare-gdz-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("svatba.jpg"), b"\xFF\xD8\xFFsvatba").unwrap();
    std::fs::write(dir.join("rodina.jpg"), b"\xFF\xD8\xFFrodina").unwrap();
    let path = dir.join("rodina.ged");
    std::fs::write(&path, FILE).unwrap();
    let (store, _) = gedcom::import_file(&path, &GedcomImportOptions::default()).unwrap();
    let gdz = dir.join("rodina.gdz");
    let export = store.export_gedcom(&Default::default()).unwrap();
    std::fs::write(&gdz, export.to_gedzip().unwrap()).unwrap();
    let opts = GedcomImportOptions {
        media_as_links: true,
        ..Default::default()
    };
    let (copy, report) = gedcom::import_file(&gdz, &opts).unwrap();
    assert!(report.warnings.is_empty(), "{:?}", report.warnings);
    let jan = person(&copy, "Jan");
    assert_eq!(jan.media.len(), 2);
    for m in &jan.media {
        assert!(copy.media_content(m.id).unwrap().is_some());
    }
    std::fs::remove_dir_all(dir).ok();
}

//! GEDCOM: soubory nepřipojené k žádné osobě se exportem neztratí.
//! Data jsou syntetická, soubory vznikají v kódu.

use atavia_core::gedcom::{self, GedcomExportOptions, GedcomImportOptions, GedcomVersion};

const FILE: &str = "0 HEAD
1 GEDC
2 VERS 5.5.1
1 CHAR UTF-8
0 @I1@ INDI
1 NAME Jan /Novák/
1 OBJE @O1@
0 @O1@ OBJE
1 FILE portret.jpg
2 FORM jpg
0 @O2@ OBJE
1 FILE matrika.jpg
2 FORM jpg
2 TITL Matrika bez osoby
0 TRLR
";

#[test]
fn unlinked_media_survive_export() {
    let dir = std::env::temp_dir().join(format!("atavia-unlinked-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("portret.jpg"), b"\xFF\xD8\xFFportret").unwrap();
    std::fs::write(dir.join("matrika.jpg"), b"\xFF\xD8\xFFmatrika").unwrap();
    let path = dir.join("rodina.ged");
    std::fs::write(&path, FILE).unwrap();
    let (store, _) = gedcom::import_file(&path, &GedcomImportOptions::default()).unwrap();
    assert_eq!(store.stats().unwrap().media, 2);

    for version in [GedcomVersion::V551, GedcomVersion::V70] {
        let export = store
            .export_gedcom(&GedcomExportOptions {
                version,
                ..Default::default()
            })
            .unwrap();
        assert_eq!(export.files.len(), 2, "{version:?}: oba soubory");
        let gdz = dir.join(format!("rodina-{version:?}.gdz"));
        std::fs::write(&gdz, export.to_gedzip().unwrap()).unwrap();
        let (copy, _) = gedcom::import_file(&gdz, &GedcomImportOptions::default()).unwrap();
        assert_eq!(copy.stats().unwrap().media, 2, "{version:?}");
    }
    std::fs::remove_dir_all(dir).ok();
}

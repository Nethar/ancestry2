//! Hledání osoby online: archiv podle místa narození a odkazy (syntetická data).

use atavia_core::{EventData, Name, NameKind, PersonData, Sex, Store};

fn person(given: &str, surname: &str, birth_surname: &str, birth: &str, place: &str) -> PersonData {
    let mut names = vec![Name {
        given: given.into(),
        surname: surname.into(),
        kind: NameKind::Primary,
        ..Default::default()
    }];
    if !birth_surname.is_empty() {
        names.push(Name {
            surname: birth_surname.into(),
            kind: NameKind::Birth,
            ..Default::default()
        });
    }
    PersonData {
        sex: Some(Sex::Female),
        living: false,
        names,
        events: vec![EventData {
            kind: "birth".into(),
            date: birth.into(),
            place: place.into(),
            ..Default::default()
        }],
        ..Default::default()
    }
}

#[test]
fn archive_from_birth_place() {
    let mut s = Store::in_memory().unwrap();
    let anna = s
        .create_person(&person(
            "Anna Marie",
            "Nováková",
            "Zkušební",
            "asi 1850",
            "Horní Sloupnice 12",
        ))
        .unwrap();
    let r = s.online_search(anna).unwrap().unwrap();
    assert_eq!(r.municipality, "Horní Sloupnice");
    assert_eq!(r.region, "Pardubický kraj");
    assert_eq!(r.archive.as_ref().map(|a| a.id), Some("soahk"));
    assert_eq!(r.birth_year, Some(1850));
    assert!(r.birth_approx);
    let fs = &r.links.iter().find(|l| l.id == "familysearch").unwrap().url;
    // v záznamech o narození rodné příjmení, rozmezí ±5 let u přibližného data
    assert!(fs.contains("q.surname=Zku%C5%A1ebn%C3%AD"), "{fs}");
    assert!(
        fs.contains("q.birthLikeDate.from=1845&q.birthLikeDate.to=1855"),
        "{fs}"
    );
    assert!(r.links.iter().any(|l| l.id == "kdejsme"));

    let jan = s
        .create_person(&person("Jan", "Zkušební", "", "3.4.1890", "Olomouc"))
        .unwrap();
    let r = s.online_search(jan).unwrap().unwrap();
    assert_eq!(r.archive.as_ref().map(|a| a.id), Some("zao"));

    // místo mimo seznam obcí: archiv neznámý, odkazy zůstávají
    let x = s
        .create_person(&person(
            "Petr",
            "Zkušební",
            "",
            "1900",
            "Zkušebnov nad Testem",
        ))
        .unwrap();
    let r = s.online_search(x).unwrap().unwrap();
    assert!(r.archive.is_none());
    assert!(r.links.iter().any(|l| l.id == "familysearch"));
}

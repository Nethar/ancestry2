//! Časová osa: pořadí po rodinách a odhad chybějících dat (syntetická data).

use atavia_core::{EventData, Name, NameKind, PersonData, Relative, RelativeSource, Sex, Store};

fn person(given: &str, sex: Sex, events: &[(&str, &str)]) -> PersonData {
    PersonData {
        sex: Some(sex),
        living: false,
        names: vec![Name {
            given: given.into(),
            surname: "Časová".into(),
            kind: NameKind::Primary,
            ..Default::default()
        }],
        events: events
            .iter()
            .map(|(k, d)| EventData {
                kind: (*k).into(),
                date: (*d).into(),
                ..Default::default()
            })
            .collect(),
        ..Default::default()
    }
}

#[test]
fn rows_by_family_and_estimates() {
    let mut s = Store::in_memory().unwrap();
    let otec = s
        .create_person(&person(
            "Otec",
            Sex::Male,
            &[("birth", "1.7.1850"), ("death", "1910")],
        ))
        .unwrap();
    // matka bez data narození: odhad z prvního dítěte
    let matka = s
        .add_relative(
            otec,
            Relative::Partner,
            &RelativeSource::New(person("Matka", Sex::Female, &[])),
        )
        .unwrap();
    let fam = s.person_card(otec).unwrap().unwrap().unions[0].family_id;
    let child = |s: &mut Store, p: PersonData| {
        s.add_relative(
            otec,
            Relative::Child { family: Some(fam) },
            &RelativeSource::New(p),
        )
        .unwrap()
    };
    let mladsi = child(&mut s, person("Mladší", Sex::Female, &[("birth", "1885")]));
    let starsi = child(&mut s, person("Starší", Sex::Male, &[("birth", "1880")]));
    // vnuk od staršího syna, bez data úmrtí
    let vnuk = s
        .add_relative(
            starsi,
            Relative::Child { family: None },
            &RelativeSource::New(person("Vnuk", Sex::Male, &[("birth", "1905")])),
        )
        .unwrap();
    // osoba úplně bez dat se vynechá
    s.create_person(&person("Neznámý", Sex::Male, &[])).unwrap();
    // samostatná osoba narozená dřív je první
    let prababicka = s
        .create_person(&person(
            "Cizí",
            Sex::Female,
            &[("birth", "1800"), ("death", "1870")],
        ))
        .unwrap();

    let t = s.timeline(None).unwrap();
    let order: Vec<i64> = t.persons.iter().map(|p| p.id).collect();
    assert_eq!(order, vec![prababicka, otec, matka, starsi, vnuk, mladsi]);
    assert_eq!(t.skipped, 1);

    let get = |id| t.persons.iter().find(|p| p.id == id).unwrap();
    let o = get(otec);
    assert!((o.from - 1850.5).abs() < 0.01 && !o.from_estimated);
    assert_eq!(o.to, 1910.0);
    let m = get(matka);
    assert!(m.from_estimated && (m.from - 1855.0).abs() < 0.01);
    assert_eq!(m.branch, otec);
    let v = get(vnuk);
    assert!(v.to_estimated && (v.to - 1965.0).abs() < 0.01);
    assert_eq!(v.parents, vec![starsi]);
    assert_eq!(v.depth, 2);
    assert_eq!(t.marriages.len(), 1);

    // výběr osob: jen otec a starší syn
    let t = s.timeline(Some(&[otec, starsi])).unwrap();
    let order: Vec<i64> = t.persons.iter().map(|p| p.id).collect();
    assert_eq!(order, vec![otec, starsi]);
    assert!(t.marriages.is_empty());
}

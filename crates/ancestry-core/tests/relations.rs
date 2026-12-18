//! Připojování příbuzných jako v Ancestry 1: zacyklení, kontroly při výběru osoby z rodokmenu.

use ancestry_core::{EventData, Name, NameKind, PersonData, Relative, RelativeSource, Sex, Store};

fn person(given: &str, sex: Sex, birth: &str, death: &str) -> PersonData {
    let mut events = Vec::new();
    for (kind, date) in [("birth", birth), ("death", death)] {
        if !date.is_empty() {
            events.push(EventData {
                kind: kind.into(),
                date: date.into(),
                ..Default::default()
            });
        }
    }
    PersonData {
        sex: Some(sex),
        living: death.is_empty(),
        names: vec![Name {
            given: given.into(),
            surname: "Novák".into(),
            kind: NameKind::Primary,
            ..Default::default()
        }],
        events,
        ..Default::default()
    }
}

fn new(s: &mut Store, anchor: i64, rel: Relative, data: PersonData) -> i64 {
    s.add_relative(anchor, rel, &RelativeSource::New(data)).unwrap()
}

#[test]
fn linking_own_descendant_as_parent_is_refused() {
    let mut s = Store::in_memory().unwrap();
    let ded = s.create_person(&person("Děd", Sex::Male, "1850", "")).unwrap();
    let otec = new(&mut s, ded, Relative::Child { family: None }, person("Otec", Sex::Male, "1880", ""));
    let syn = new(&mut s, otec, Relative::Child { family: None }, person("Syn", Sex::Male, "1910", ""));

    // vnuk jako otec dědečka
    let warnings = s.check_link(ded, Relative::Parent, syn).unwrap();
    assert!(warnings.iter().any(|w| w.contains("Zacyklení")), "{warnings:?}");
    let err = s
        .add_relative(ded, Relative::Parent, &RelativeSource::Existing(syn))
        .unwrap_err();
    assert!(err.to_string().contains("Zacyklení"), "{err}");
    // děd jako dítě vnuka
    let err = s
        .add_relative(syn, Relative::Child { family: None }, &RelativeSource::Existing(ded))
        .unwrap_err();
    assert!(err.to_string().contains("Zacyklení"), "{err}");
    // úprava se neprovedla
    assert!(s.person_card(ded).unwrap().unwrap().parents.is_empty());
}

#[test]
fn check_link_reports_impossible_dates() {
    let mut s = Store::in_memory().unwrap();
    let dite = s.create_person(&person("Dítě", Sex::Male, "1900", "")).unwrap();
    let mlady = s.create_person(&person("Mladý", Sex::Male, "1905", "")).unwrap();
    let w = s.check_link(dite, Relative::Parent, mlady).unwrap();
    assert!(!w.is_empty(), "otec mladší než dítě má upozornit");

    let stara = s.create_person(&person("Stará", Sex::Female, "1700", "1760")).unwrap();
    let w = s.check_link(dite, Relative::Partner, stara).unwrap();
    assert!(w.iter().any(|w| w.contains("zemřela dřív")), "{w:?}");

    let otec = s.create_person(&person("Otec", Sex::Male, "1870", "")).unwrap();
    assert!(s.check_link(dite, Relative::Parent, otec).unwrap().is_empty());
}

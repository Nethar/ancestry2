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
    s.add_relative(anchor, rel, &RelativeSource::New(data))
        .unwrap()
}

#[test]
fn linking_own_descendant_as_parent_is_refused() {
    let mut s = Store::in_memory().unwrap();
    let ded = s
        .create_person(&person("Děd", Sex::Male, "1850", ""))
        .unwrap();
    let otec = new(
        &mut s,
        ded,
        Relative::Child { family: None },
        person("Otec", Sex::Male, "1880", ""),
    );
    let syn = new(
        &mut s,
        otec,
        Relative::Child { family: None },
        person("Syn", Sex::Male, "1910", ""),
    );

    // vnuk jako otec dědečka
    let warnings = s.check_link(ded, Relative::Parent, syn).unwrap();
    assert!(
        warnings.iter().any(|w| w.contains("Zacyklení")),
        "{warnings:?}"
    );
    let err = s
        .add_relative(ded, Relative::Parent, &RelativeSource::Existing(syn))
        .unwrap_err();
    assert!(err.to_string().contains("Zacyklení"), "{err}");
    // děd jako dítě vnuka
    let err = s
        .add_relative(
            syn,
            Relative::Child { family: None },
            &RelativeSource::Existing(ded),
        )
        .unwrap_err();
    assert!(err.to_string().contains("Zacyklení"), "{err}");
    // úprava se neprovedla
    assert!(s.person_card(ded).unwrap().unwrap().parents.is_empty());
}

#[test]
fn check_link_reports_impossible_dates() {
    let mut s = Store::in_memory().unwrap();
    let dite = s
        .create_person(&person("Dítě", Sex::Male, "1900", ""))
        .unwrap();
    let mlady = s
        .create_person(&person("Mladý", Sex::Male, "1905", ""))
        .unwrap();
    let w = s.check_link(dite, Relative::Parent, mlady).unwrap();
    assert!(!w.is_empty(), "otec mladší než dítě má upozornit");

    let stara = s
        .create_person(&person("Stará", Sex::Female, "1700", "1760"))
        .unwrap();
    let w = s.check_link(dite, Relative::Partner, stara).unwrap();
    assert!(w.iter().any(|w| w.contains("zemřela dřív")), "{w:?}");

    let otec = s
        .create_person(&person("Otec", Sex::Male, "1870", ""))
        .unwrap();
    assert!(
        s.check_link(dite, Relative::Parent, otec)
            .unwrap()
            .is_empty()
    );
}

#[test]
fn existing_child_with_parents_is_moved_and_keeps_mother() {
    let mut s = Store::in_memory().unwrap();
    let matka = s
        .create_person(&person("Matka", Sex::Female, "1870", ""))
        .unwrap();
    let dite = new(
        &mut s,
        matka,
        Relative::Child { family: None },
        person("Dítě", Sex::Male, "1900", ""),
    );
    let omyl = new(
        &mut s,
        dite,
        Relative::Parent,
        person("Omyl", Sex::Male, "1865", ""),
    );
    let otec = s
        .create_person(&person("Otec", Sex::Male, "1868", ""))
        .unwrap();

    let w = s
        .check_link(otec, Relative::Child { family: None }, dite)
        .unwrap();
    assert!(w.iter().any(|w| w.contains("přeřadí")), "{w:?}");
    s.add_relative(
        otec,
        Relative::Child { family: None },
        &RelativeSource::Existing(dite),
    )
    .unwrap();
    let card = s.person_card(dite).unwrap().unwrap();
    assert_eq!(card.parents[0].father.as_ref().unwrap().id, otec);
    assert_eq!(card.parents[0].mother.as_ref().unwrap().id, matka);
    // původní otec zůstal v rodokmenu, s matkou už společné dítě nemá
    let omyl_card = s.person_card(omyl).unwrap().unwrap();
    assert!(omyl_card.unions.iter().all(|u| u.children.is_empty()));
    s.undo().unwrap();
    let card = s.person_card(dite).unwrap().unwrap();
    assert_eq!(card.parents[0].father.as_ref().unwrap().id, omyl);
}

#[test]
fn partner_can_be_filled_in_and_changed_keeping_children() {
    let mut s = Store::in_memory().unwrap();
    let matka = s
        .create_person(&person("Matka", Sex::Female, "1870", ""))
        .unwrap();
    let dite = new(
        &mut s,
        matka,
        Relative::Child { family: None },
        person("Dítě", Sex::Male, "1900", ""),
    );
    let family = s.person_card(matka).unwrap().unwrap().unions[0].family_id;

    let otec = s
        .set_partner(
            family,
            None,
            &RelativeSource::New(person("Otec", Sex::Male, "1865", "")),
        )
        .unwrap();
    let card = s.person_card(dite).unwrap().unwrap();
    assert_eq!(card.parents[0].father.as_ref().unwrap().id, otec);

    let jiny = s
        .create_person(&person("Jiný", Sex::Male, "1866", ""))
        .unwrap();
    s.set_partner(family, Some(otec), &RelativeSource::Existing(jiny))
        .unwrap();
    let card = s.person_card(matka).unwrap().unwrap();
    assert_eq!(card.unions.len(), 1);
    assert_eq!(card.unions[0].partner.as_ref().unwrap().id, jiny);
    assert_eq!(card.unions[0].children[0].id, dite);
    // dítě jako partner vlastní matky by zacyklilo rodokmen
    assert!(
        s.set_partner(family, Some(jiny), &RelativeSource::Existing(dite))
            .is_err()
    );
}

#[test]
fn partners_children_can_be_assigned_to_the_union() {
    let mut s = Store::in_memory().unwrap();
    let vdova = s
        .create_person(&person("Vdova", Sex::Female, "1870", ""))
        .unwrap();
    let dite = new(
        &mut s,
        vdova,
        Relative::Child { family: None },
        person("Dítě", Sex::Male, "1895", ""),
    );
    let muz = new(
        &mut s,
        vdova,
        Relative::Partner,
        person("Muž", Sex::Male, "1868", ""),
    );
    let union = s
        .person_card(vdova)
        .unwrap()
        .unwrap()
        .unions
        .iter()
        .find(|u| u.partner.as_ref().map(|p| p.id) == Some(muz))
        .unwrap()
        .family_id;
    s.assign_children(union, &[dite]).unwrap();
    let card = s.person_card(dite).unwrap().unwrap();
    assert_eq!(card.parents[0].father.as_ref().unwrap().id, muz);
    assert_eq!(card.parents[0].mother.as_ref().unwrap().id, vdova);
    // cizí dítě přiřadit nejde
    let cizi = s
        .create_person(&person("Cizí", Sex::Male, "1900", ""))
        .unwrap();
    assert!(s.assign_children(union, &[cizi]).is_err());
}

#[test]
fn father_unknown_is_kept_until_a_father_is_added() {
    use ancestry_core::gedcom::{
        GedcomExportOptions, GedcomImportOptions, MediaSource, parse::parse,
    };
    let mut s = Store::in_memory().unwrap();
    let matka = s
        .create_person(&person("Matka", Sex::Female, "1870", ""))
        .unwrap();
    let dite = new(
        &mut s,
        matka,
        Relative::Child { family: None },
        person("Dítě", Sex::Male, "1900", ""),
    );
    s.set_father_unknown(dite, true).unwrap();
    assert!(s.person_card(dite).unwrap().unwrap().father_unknown);
    let summary = s.person_summary_text(dite).unwrap().unwrap();
    assert!(summary.contains("otec neznámý"), "{summary}");

    // přes GEDCOM se údaj přenese
    let text = s
        .export_gedcom(&GedcomExportOptions::default())
        .unwrap()
        .text;
    assert!(text.contains("1 _FATHER_UNKNOWN Y"));
    let mut copy = Store::in_memory().unwrap();
    copy.import_gedcom(
        &parse(text.as_bytes()),
        "x",
        MediaSource::None,
        &GedcomImportOptions::default(),
    )
    .unwrap();
    let id = copy
        .person_summaries()
        .unwrap()
        .into_iter()
        .find(|p| p.given == "Dítě")
        .unwrap()
        .id;
    assert!(copy.person_card(id).unwrap().unwrap().father_unknown);

    // s doplněným otcem údaj zmizí; otce mající osobě ho nastavit nejde
    new(
        &mut s,
        dite,
        Relative::Parent,
        person("Otec", Sex::Male, "1865", ""),
    );
    assert!(!s.person_card(dite).unwrap().unwrap().father_unknown);
    assert!(s.set_father_unknown(dite, true).is_err());
}

/// Soubor verze 5 dostane při otevření sloupec „otec neznámý“.
#[test]
fn version_5_file_gets_father_unknown() {
    let dir = std::env::temp_dir().join(format!("ancestry-relations-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("v5.ancestry");
    let id = {
        let mut s = Store::open(&path).unwrap();
        let id = s
            .create_person(&person("Jan", Sex::Male, "1900", ""))
            .unwrap();
        s.save_as(&path).unwrap();
        id
    };
    {
        let conn = rusqlite::Connection::open(&path).unwrap();
        conn.execute_batch("ALTER TABLE person DROP COLUMN father_unknown")
            .unwrap();
        conn.pragma_update(None, "user_version", 5).unwrap();
    }
    let mut s = Store::open(&path).unwrap();
    assert!(!s.person_card(id).unwrap().unwrap().father_unknown);
    s.set_father_unknown(id, true).unwrap();
    assert!(s.person_card(id).unwrap().unwrap().father_unknown);
    drop(s);
    let version: i64 = rusqlite::Connection::open(&path)
        .unwrap()
        .pragma_query_value(None, "user_version", |r| r.get(0))
        .unwrap();
    assert_eq!(version, ancestry_core::store::SCHEMA_VERSION);
    std::fs::remove_dir_all(dir).ok();
}

#[test]
fn card_lists_grandparents_and_grandchildren() {
    let mut s = Store::in_memory().unwrap();
    let ded = s
        .create_person(&person("Děd", Sex::Male, "1850", ""))
        .unwrap();
    let otec = new(
        &mut s,
        ded,
        Relative::Child { family: None },
        person("Otec", Sex::Male, "1880", ""),
    );
    let syn = new(
        &mut s,
        otec,
        Relative::Child { family: None },
        person("Syn", Sex::Male, "1910", ""),
    );
    let card = s.person_card(syn).unwrap().unwrap();
    assert_eq!(card.grandparents, vec![ded]);
    assert!(card.grandchildren.is_empty());
    let card = s.person_card(ded).unwrap().unwrap();
    assert_eq!(card.grandchildren, vec![syn]);
    assert!(card.grandparents.is_empty());
}

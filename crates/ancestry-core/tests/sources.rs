//! Prameny, citace a osoby v roli u události.

use std::collections::BTreeMap;

use ancestry_core::card::EventDetail;
use ancestry_core::gedcom::{GedcomExportOptions, GedcomImportOptions, GedcomVersion};
use ancestry_core::media::merge::MergeChoices;
use ancestry_core::sources::{Citation, SourceData};
use ancestry_core::{EventData, Name, NameKind, PersonData, Sex, Store};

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

fn person(given: &str, surname: &str, sex: Sex, events: Vec<EventData>) -> PersonData {
    PersonData {
        sex: Some(sex),
        living: false,
        names: vec![name(given, surname)],
        events,
        ..Default::default()
    }
}

fn matrika() -> SourceData {
    SourceData {
        title: "Matrika N 1784–1830".into(),
        author: "Fara Mirotice".into(),
        repository: "SOA Třeboň".into(),
        call_number: "Mirotice 12".into(),
        url: "https://example.org/matrika/12".into(),
        note: "Latinsky".into(),
    }
}

fn citation(source: i64, page: &str) -> Citation {
    Citation {
        source,
        page: page.into(),
        url: format!("https://example.org/snimek/{page}"),
        note: "zápis č. 3".into(),
        ..Default::default()
    }
}

/// Jan (pokřtěný, kmotr Karel propojený s osobou), pramen u křtu i u osoby.
fn sample() -> (Store, i64, i64, i64) {
    let mut s = Store::in_memory().unwrap();
    let karel = s
        .create_person(&person("Karel", "Kmotr", Sex::Male, vec![]))
        .unwrap();
    let src = s.create_source(&matrika()).unwrap();
    let mut jan = person(
        "Jan",
        "Novák",
        Sex::Male,
        vec![EventData {
            kind: "baptism".into(),
            date: "3.3.1800".into(),
            place: "Mirotice".into(),
            details: vec![
                EventDetail {
                    kind: "godparent".into(),
                    value: "Carolus Kmotr".into(),
                    person: Some(karel),
                },
                EventDetail {
                    kind: "witness".into(),
                    value: "Josef Svědek".into(),
                    person: None,
                },
            ],
            citations: Some(vec![citation(src, "fol. 12")]),
            ..Default::default()
        }],
    );
    jan.citations = Some(vec![citation(src, "fol. 40")]);
    let jan = s.create_person(&jan).unwrap();
    (s, jan, karel, src)
}

#[test]
fn sources_citations_and_roles() {
    let (mut s, jan, karel, src) = sample();
    let card = s.person_card(jan).unwrap().unwrap();
    let ev = &card.events[0];
    assert_eq!(ev.citations.len(), 1);
    assert_eq!(ev.citations[0].page, "fol. 12");
    assert_eq!(ev.details[0].person, Some(karel));
    assert_eq!(card.citations[0].page, "fol. 40");

    // Karel vidí, kde byl kmotrem
    let roles = s.person_card(karel).unwrap().unwrap().roles;
    assert_eq!(roles.len(), 1);
    assert_eq!(roles[0].role, "godparent");
    assert_eq!(roles[0].event_kind, "baptism");
    assert_eq!(roles[0].people[0].id, jan);

    let list = s.sources().unwrap();
    assert_eq!(list.len(), 1);
    assert_eq!(list[0].citations, 2);
    assert_eq!(list[0].data, matrika());
    let uses = s.source_uses(src).unwrap();
    assert_eq!(uses.len(), 2);
    assert!(
        uses.iter()
            .any(|u| u.event_kind.as_deref() == Some("baptism"))
    );
    assert!(uses.iter().all(|u| u.people[0].id == jan));

    // uložení formuláře bez citací (None) je ponechá
    let mut data = person("Jan", "Novák", Sex::Male, vec![]);
    data.events = card
        .events
        .iter()
        .map(|e| EventData {
            id: Some(e.id),
            kind: e.kind.clone(),
            date: e.date.clone(),
            place: e.place.clone(),
            details: e.details.clone(),
            ..Default::default()
        })
        .collect();
    s.update_person(jan, &data).unwrap();
    let card = s.person_card(jan).unwrap().unwrap();
    assert_eq!(card.events[0].citations.len(), 1);
    assert_eq!(card.citations.len(), 1);
    assert_eq!(card.events[0].details[0].person, Some(karel));

    // smazání kmotra: jméno zůstane, odkaz zmizí
    s.delete_person(karel).unwrap();
    let card = s.person_card(jan).unwrap().unwrap();
    assert_eq!(card.events[0].details[0].value, "Carolus Kmotr");
    assert_eq!(card.events[0].details[0].person, None);
    s.undo().unwrap();
    let card = s.person_card(jan).unwrap().unwrap();
    assert_eq!(card.events[0].details[0].person, Some(karel));

    // úprava a smazání pramene, Zpět vše vrátí
    let mut d = matrika();
    d.title = "Matrika N 1784–1831".into();
    s.update_source(src, &d).unwrap();
    assert_eq!(s.sources().unwrap()[0].data.title, "Matrika N 1784–1831");
    assert!(s.update_source(src, &SourceData::default()).is_err());
    s.delete_source(src).unwrap();
    assert!(s.sources().unwrap().is_empty());
    assert!(
        s.person_card(jan).unwrap().unwrap().events[0]
            .citations
            .is_empty()
    );
    s.undo().unwrap();
    assert_eq!(
        s.person_card(jan).unwrap().unwrap().events[0]
            .citations
            .len(),
        1
    );
}

#[test]
fn merging_sources_moves_citations() {
    let (mut s, jan, _, src) = sample();
    let other = s
        .create_source(&SourceData {
            title: "Matrika N (duplicitní)".into(),
            ..Default::default()
        })
        .unwrap();
    let mut data = person("Petr", "Novák", Sex::Male, vec![]);
    data.citations = Some(vec![citation(other, "1")]);
    s.create_person(&data).unwrap();
    s.merge_sources(src, other).unwrap();
    let list = s.sources().unwrap();
    assert_eq!(list.len(), 1);
    assert_eq!(list[0].citations, 3);
    assert_eq!(s.person_card(jan).unwrap().unwrap().citations.len(), 1);
}

/// Prameny, citace a propojené osoby projdou exportem a importem GEDCOM v obou verzích.
#[test]
fn gedcom_roundtrip_keeps_sources() {
    let (s, _, _, _) = sample();
    for version in [GedcomVersion::V551, GedcomVersion::V70] {
        let text = s
            .export_gedcom(&GedcomExportOptions {
                version,
                ..Default::default()
            })
            .unwrap()
            .text;
        assert!(text.contains("SOA Třeboň"), "{text}");
        let mut copy = Store::in_memory().unwrap();
        copy.import_gedcom(
            &ancestry_core::gedcom::parse::parse(text.as_bytes()),
            "x",
            ancestry_core::gedcom::MediaSource::None,
            &GedcomImportOptions::default(),
        )
        .unwrap();
        let sources = copy.sources().unwrap();
        assert_eq!(sources.len(), 1, "{version:?}");
        assert_eq!(sources[0].data, matrika(), "{version:?}");
        let people = copy.person_summaries().unwrap();
        let id = |g: &str| people.iter().find(|p| p.given == g).unwrap().id;
        let card = copy.person_card(id("Jan")).unwrap().unwrap();
        let ev = &card.events[0];
        assert_eq!(ev.citations.len(), 1, "{version:?}");
        assert_eq!(ev.citations[0].page, "fol. 12");
        assert_eq!(ev.citations[0].url, "https://example.org/snimek/fol. 12");
        assert_eq!(ev.citations[0].note, "zápis č. 3");
        assert_eq!(card.citations[0].page, "fol. 40", "{version:?}");
        let godparent = ev.details.iter().find(|d| d.kind == "godparent").unwrap();
        assert_eq!(godparent.value, "Carolus Kmotr", "{version:?}");
        assert_eq!(godparent.person, Some(id("Karel")), "{version:?}");
        // GEDCOM 5.5.1 zná jen svědky jako text (_WITN), proto „witnesses“
        let witness = ev
            .details
            .iter()
            .find(|d| d.kind.starts_with("witness"))
            .unwrap();
        assert_eq!(witness.value, "Josef Svědek", "{version:?}");
    }
}

/// Spojení rodokmenů převezme prameny, citace i propojené kmotry
/// a nezruší propojení v tomto rodokmenu.
#[test]
fn merging_trees_keeps_sources_and_links() {
    let (mut this, jan, karel, _) = sample();
    let (other, ojan, okarel, _) = sample();
    // druhý rodokmen má navíc Annu s vlastním pramenem a kmotrem Karlem
    let mut other = other;
    let src2 = other
        .create_source(&SourceData {
            title: "Sčítání lidu 1921".into(),
            ..Default::default()
        })
        .unwrap();
    other
        .create_person(&person(
            "Anna",
            "Nová",
            Sex::Female,
            vec![EventData {
                kind: "baptism".into(),
                date: "1.1.1801".into(),
                details: vec![EventDetail {
                    kind: "godparent".into(),
                    value: "Karel Kmotr".into(),
                    person: Some(okarel),
                }],
                citations: Some(vec![citation(src2, "8")]),
                ..Default::default()
            }],
        ))
        .unwrap();
    let pairs: BTreeMap<i64, i64> = [(ojan, jan), (okarel, karel)].into();
    this.merge_from(&other, &pairs, &MergeChoices::new(), "druhý")
        .unwrap();

    // stejná matrika se nezaložila dvakrát, sčítání přibylo
    let sources = this.sources().unwrap();
    assert_eq!(sources.len(), 2);
    // u Jana se citace nezdvojily a kmotr zůstal propojený
    let card = this.person_card(jan).unwrap().unwrap();
    assert_eq!(card.events[0].citations.len(), 1);
    assert_eq!(card.citations.len(), 1);
    assert_eq!(card.events[0].details[0].person, Some(karel));
    // Anna má citaci a kmotr je propojený s Karlem tohoto rodokmenu
    let anna = this
        .person_summaries()
        .unwrap()
        .into_iter()
        .find(|p| p.given == "Anna")
        .unwrap()
        .id;
    let card = this.person_card(anna).unwrap().unwrap();
    assert_eq!(card.events[0].citations[0].page, "8");
    let census = sources
        .iter()
        .find(|s| s.data.title == "Sčítání lidu 1921")
        .unwrap();
    assert_eq!(card.events[0].citations[0].source, census.id);
    assert_eq!(card.events[0].details[0].person, Some(karel));
    assert_eq!(this.person_card(karel).unwrap().unwrap().roles.len(), 2);
}

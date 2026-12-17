//! Krajní případy napříč funkcemi: prázdný rodokmen, osoba bez jména, nemožná data,
//! 29. únor, dlouhá jména a znaky HTML. Každá funkce musí doběhnout bez chyby.

use ancestry_core::calendar::{
    AnniversaryFilter, AnniversaryScope, FrequencyOptions, IcsOptions, ListOrder, Ymd,
};
use ancestry_core::forms::FormSelection;
use ancestry_core::gedcom::import::MediaSource;
use ancestry_core::web::{TableOptions, build_table};
use ancestry_core::{EventData, Name, NameKind, PersonData, Store, TreeOptions};

/// Spustí všechny přehledy a exporty nad celým rodokmenem; vrátí seznam chyb.
fn run_everything(s: &Store) -> Vec<String> {
    let today = Ymd {
        year: 2028,
        month: 2,
        day: 29,
    };
    let filter = AnniversaryFilter::default();
    let mut errors = Vec::new();
    let mut check = |what: &str, r: Result<(), String>| {
        if let Err(e) = r {
            errors.push(format!("{what}: {e}"));
        }
    };
    let e = |e: ancestry_core::StoreError| e.to_string();
    check("kontrola", s.check_tree().map(|_| ()).map_err(e));
    check(
        "statistika",
        s.tree_statistics(today).map(|_| ()).map_err(e),
    );
    check(
        "četnosti jmen",
        s.name_frequencies(&FrequencyOptions::default())
            .map(|_| ())
            .map_err(e),
    );
    check(
        "kalendář ics",
        s.anniversaries_ics(&IcsOptions::default(), "20280229T000000Z")
            .map(|_| ())
            .map_err(e),
    );
    for scope in [
        AnniversaryScope::Day,
        AnniversaryScope::Month,
        AnniversaryScope::Year,
    ] {
        check(
            "výročí",
            s.anniversaries(today, scope, &filter)
                .map(|_| ())
                .map_err(e),
        );
    }
    check(
        "nadcházející výročí",
        s.upcoming_anniversaries(today, 30, &filter)
            .map(|_| ())
            .map_err(e),
    );
    for order in [
        ListOrder::Generations,
        ListOrder::Alphabetical,
        ListOrder::Chronological,
    ] {
        check(
            "seznam osob",
            s.person_list(None, order).map(|_| ()).map_err(e),
        );
    }
    check(
        "nepřipojené",
        s.unconnected_persons().map(|_| ()).map_err(e),
    );
    check("o rodokmenu", s.tree_info().map(|_| ()).map_err(e));
    for sel in [FormSelection::All, FormSelection::Blank] {
        check("formuláře", s.person_forms(sel).map(|_| ()).map_err(e));
    }
    check(
        "tabulka",
        build_table(s, &TableOptions::default(), None)
            .map(|_| ())
            .map_err(e),
    );
    check(
        "web",
        ancestry_core::web::generate(s, &Default::default())
            .map_err(e)
            .and_then(|site| site.to_zip("web").map(|_| ()).map_err(|e| e.to_string())),
    );
    check(
        "GEDCOM",
        s.export_gedcom(&Default::default())
            .and_then(|g| g.to_gedzip())
            .map(|_| ())
            .map_err(e),
    );
    for id in s.person_ids().unwrap() {
        check(
            "strom",
            s.tree_graph(id, 3, 3, &TreeOptions::default())
                .map(|_| ())
                .map_err(e),
        );
        check("rodina", s.family_tree(id, None).map(|_| ()).map_err(e));
        check("shrnutí", s.person_summary_text(id).map(|_| ()).map_err(e));
    }
    errors
}

#[test]
fn empty_tree_everything_works() {
    let s = Store::in_memory().unwrap();
    assert_eq!(run_everything(&s), Vec::<String>::new());
}

#[test]
fn odd_persons_everything_works_and_roundtrips() {
    let mut s = Store::in_memory().unwrap();
    // bez jména, s nemožným datem a znaky, které by rozbily HTML nebo XML
    s.create_person(&PersonData {
        events: vec![
            EventData {
                kind: "birth".into(),
                date: "29.2.1900".into(),
                ..Default::default()
            },
            EventData {
                kind: "death".into(),
                date: "31.4.1950".into(),
                ..Default::default()
            },
            EventData {
                kind: "baptism".into(),
                date: "před 1800".into(),
                place: "Ústí nad Labem / 🌍 \"<script>\"".into(),
                ..Default::default()
            },
        ],
        ..Default::default()
    })
    .unwrap();
    let long = "A".repeat(500);
    s.create_person(&PersonData {
        names: vec![Name {
            given: long.clone(),
            surname: "Ž&<>\"'".into(),
            kind: NameKind::Primary,
            ..Default::default()
        }],
        events: vec![EventData {
            kind: "birth".into(),
            date: "29.2.2000".into(),
            ..Default::default()
        }],
        ..Default::default()
    })
    .unwrap();
    assert_eq!(run_everything(&s), Vec::<String>::new());

    // narození 29. února: v nepřestupném roce se připomene 28. února
    let up = s
        .upcoming_anniversaries(
            Ymd {
                year: 2027,
                month: 2,
                day: 27,
            },
            5,
            &AnniversaryFilter::default(),
        )
        .unwrap();
    assert_eq!(up.len(), 2, "{up:?}");

    // GEDCOM tam a zpět zachová dlouhé jméno i zvláštní znaky
    let g = s.export_gedcom(&Default::default()).unwrap();
    let mut back = Store::in_memory().unwrap();
    let file = ancestry_core::gedcom::parse::parse(g.text.as_bytes());
    back.import_gedcom(&file, "zpět", MediaSource::None, &Default::default())
        .unwrap();
    let names: Vec<(String, String)> = back
        .person_ids()
        .unwrap()
        .into_iter()
        .filter_map(|id| back.person_card(id).unwrap())
        .filter_map(|c| {
            c.names
                .first()
                .map(|n| (n.given.clone(), n.surname.clone()))
        })
        .collect();
    assert!(names.contains(&(long, "Ž&<>\"'".into())), "{names:?}");

    // smazat všechny a Zpět vrátí všechny
    let all = s.person_ids().unwrap();
    s.delete_persons(&all).unwrap();
    assert!(s.person_ids().unwrap().is_empty());
    s.undo().unwrap();
    assert_eq!(s.person_ids().unwrap(), all);
}

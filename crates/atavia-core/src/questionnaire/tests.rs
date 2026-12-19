use super::answers::{self, Anchor, Answers, Change, NewPerson, PersonAnswer, UnionAnswer};
use super::*;
use crate::edit::{EventData, PersonData, Relative, RelativeSource};
use crate::model::{Name, Sex};

fn person(sex: Sex, given: &str, surname: &str, birth: &str) -> PersonData {
    PersonData {
        sex: Some(sex),
        living: false,
        names: vec![Name {
            kind: NameKind::Primary,
            given: given.into(),
            surname: surname.into(),
            ..Default::default()
        }],
        events: vec![EventData {
            kind: "birth".into(),
            date: birth.into(),
            place: "Mirotice".into(),
            ..Default::default()
        }],
        ..Default::default()
    }
}

/// Dědeček Josef s babičkou Annou, jejich syn Jan s manželkou Marií a vnuk Petr.
fn family() -> (Store, [PersonId; 5]) {
    let mut s = Store::in_memory().unwrap();
    s.set_tree_name("Novákovi").unwrap();
    let jan = s
        .create_person(&person(Sex::Male, "Jan", "Novák", "1920"))
        .unwrap();
    let add = |s: &mut Store, to, rel, p| s.add_relative(to, rel, &RelativeSource::New(p)).unwrap();
    let josef = add(
        &mut s,
        jan,
        Relative::Parent,
        person(Sex::Male, "Josef", "Novák", "1890"),
    );
    let anna = add(
        &mut s,
        jan,
        Relative::Parent,
        person(Sex::Female, "Anna", "Nováková", "1895"),
    );
    let marie = add(
        &mut s,
        jan,
        Relative::Partner,
        person(Sex::Female, "Marie", "Nováková", "1922"),
    );
    let union = s.person_card(jan).unwrap().unwrap().unions[0].family_id;
    let petr = add(
        &mut s,
        jan,
        Relative::Child {
            family: Some(union),
        },
        person(Sex::Male, "Petr", "Novák", "1950"),
    );
    (s, [josef, anna, jan, marie, petr])
}

fn ids(q: &Questionnaire) -> Vec<PersonId> {
    q.persons.iter().map(|p| p.id).collect()
}

#[test]
fn scopes() {
    let (s, [josef, anna, jan, marie, petr]) = family();
    let q = s.questionnaire(jan, Scope::Family).unwrap();
    assert_eq!(q.tree_name, "Novákovi");
    assert_eq!(q.token.len(), 12);
    assert_eq!(q.persons[0].id, jan);
    let mut got = ids(&q);
    got.sort();
    let mut all = vec![josef, anna, jan, marie, petr];
    all.sort();
    assert_eq!(got, all);

    assert_eq!(
        ids(&s.questionnaire(petr, Scope::Ancestors).unwrap()).len(),
        5
    );
    let anc = ids(&s.questionnaire(jan, Scope::Ancestors).unwrap());
    assert_eq!(anc, vec![jan, josef, anna]);
    let desc = ids(&s.questionnaire(josef, Scope::Descendants).unwrap());
    // Josef, jeho partnerka Anna, syn Jan, Janova manželka Marie a vnuk Petr
    assert_eq!(desc.len(), 5);
    assert!(desc.contains(&marie) && desc.contains(&petr) && desc.contains(&anna));

    let p = &s.questionnaire(jan, Scope::Family).unwrap().persons[0];
    assert_eq!((p.given.as_str(), p.surname.as_str()), ("Jan", "Novák"));
    assert_eq!(p.birth_date, "1920");
    assert_eq!(p.father, Some(josef));
    assert_eq!(p.mother_name, "Anna Nováková");
    assert_eq!(p.unions.len(), 1);
    assert_eq!(p.unions[0].partner, Some(marie));
    assert_eq!(p.children, vec![(petr, "Petr Novák".to_string())]);
}

fn change(was: &str, new: &str) -> Change {
    Change {
        was: was.into(),
        new: new.into(),
    }
}

/// Text odpovědi, jak ho vytvoří dotazník: shrnutí a blok Base64 zalomený po 76 znacích.
fn mail(a: &Answers) -> String {
    let json = serde_json::to_string(a).unwrap();
    let b64 = b64(json.as_bytes());
    let lines: Vec<&str> = b64
        .as_bytes()
        .chunks(76)
        .map(|c| std::str::from_utf8(c).unwrap())
        .collect();
    format!(
        "Dobrý den, posílám odpovědi.\n\n{}\n{}\n{}\n",
        answers::BEGIN,
        lines.join("\n"),
        answers::END
    )
}

fn sample(jan: PersonId, marie: PersonId, family: i64) -> Answers {
    let mut changes = BTreeMap::new();
    changes.insert("birth_date".to_string(), change("1920", "12. 3. 1920"));
    changes.insert("occupation".to_string(), change("", "kovář"));
    changes.insert("death_place".to_string(), change("", ""));
    let mut marie_changes = BTreeMap::new();
    marie_changes.insert("birth_surname".to_string(), change("", "Dvořáková"));
    let mut union = BTreeMap::new();
    union.insert("marriage_date".to_string(), change("", "1948"));
    Answers {
        format: answers::FORMAT.into(),
        v: 1,
        token: "abc".into(),
        tree: "Novákovi".into(),
        respondent: "Teta Věra".into(),
        persons: vec![
            PersonAnswer {
                id: jan,
                name: "Jan Novák".into(),
                changes,
                note: "Byl to veselý člověk, hrál na housle.".into(),
            },
            PersonAnswer {
                id: marie,
                name: "Marie Nováková".into(),
                changes: marie_changes,
                note: String::new(),
            },
        ],
        unions: vec![UnionAnswer {
            family,
            person: jan,
            partner_name: "Marie Nováková".into(),
            changes: union,
        }],
        added: vec![
            NewPerson {
                key: "n1".into(),
                relation: "child".into(),
                of: Anchor::Person(jan),
                family: Some(family),
                sex: "F".into(),
                given: "Eva".into(),
                surname: "Nováková".into(),
                birth_date: "1952".into(),
                ..Default::default()
            },
            NewPerson {
                key: "n2".into(),
                relation: "partner".into(),
                of: Anchor::New("n1".into()),
                sex: "M".into(),
                given: "Karel".into(),
                surname: "Svoboda".into(),
                ..Default::default()
            },
        ],
        note: "Víc toho nevím.".into(),
    }
}

#[test]
fn answers_roundtrip_and_apply() {
    let (mut s, [_, _, jan, marie, petr]) = family();
    let family = s.person_card(jan).unwrap().unwrap().unions[0].family_id;
    let a = sample(jan, marie, family);
    // e-mailový klient odpověď ocituje
    let quoted: String = mail(&a).lines().map(|l| format!("> {l}\n")).collect();
    let parsed = answers::parse(&quoted).unwrap();
    assert_eq!(parsed, a);
    assert!(answers::parse("nic tu není").is_err());

    let review = s.answers_review(&parsed).unwrap();
    assert!(review.tree_matches);
    let keys: Vec<&str> = review.items.iter().map(|i| i.key.as_str()).collect();
    assert_eq!(
        keys,
        [
            &format!("p{jan}.birth_date")[..],
            &format!("p{jan}.occupation"),
            &format!("p{jan}.note"),
            &format!("p{marie}.birth_surname"),
            &format!("u{family}.marriage_date"),
            "n.n1",
            "n.n2",
        ]
    );
    assert!(review.items.iter().all(|i| !i.conflict && !i.blocked));
    assert_eq!(review.items[5].new, "Eva Nováková, * 1952");

    // povolání nepřijato
    let accepted: Vec<String> = keys
        .iter()
        .filter(|k| !k.ends_with("occupation"))
        .map(|k| k.to_string())
        .collect();
    let n = s.apply_answers(&parsed, &accepted, "19. 12. 2026").unwrap();
    assert_eq!(n, 6);

    let card = s.person_card(jan).unwrap().unwrap();
    assert_eq!(
        card.events.iter().find(|e| e.kind == "birth").unwrap().date,
        "12. 3. 1920"
    );
    assert_eq!(
        card.events
            .iter()
            .find(|e| e.kind == "birth")
            .unwrap()
            .place,
        "Mirotice"
    );
    assert!(!card.events.iter().any(|e| e.kind == "occupation"));
    assert!(
        card.notes
            .iter()
            .any(|n| n.text.contains("hrál na housle") && n.text.contains("Teta Věra"))
    );
    assert_eq!(card.citations.len(), 1);
    let union = &card.unions[0];
    assert_eq!(
        union
            .events
            .iter()
            .find(|e| e.kind == "marriage")
            .unwrap()
            .date,
        "1948"
    );
    let eva = union.children.iter().find(|c| c.id != petr).unwrap();
    assert_eq!(eva.name, "Eva Nováková");
    let eva_card = s.person_card(eva.id).unwrap().unwrap();
    assert_eq!(
        eva_card.unions[0].partner.as_ref().unwrap().name,
        "Karel Svoboda"
    );
    let marie_card = s.person_card(marie).unwrap().unwrap();
    assert!(
        marie_card
            .names
            .iter()
            .any(|n| n.kind == NameKind::Birth && n.surname == "Dvořáková")
    );

    // celé jde jedním krokem vrátit
    s.undo().unwrap();
    let card = s.person_card(jan).unwrap().unwrap();
    assert_eq!(
        card.events.iter().find(|e| e.kind == "birth").unwrap().date,
        "1920"
    );
    assert_eq!(card.unions[0].children.len(), 1);
    assert!(s.sources().unwrap().is_empty());
}

#[test]
fn conflicts_and_blocked() {
    let (mut s, [_, _, jan, marie, _]) = family();
    let family = s.person_card(jan).unwrap().unwrap().unions[0].family_id;
    let a = sample(jan, marie, family);
    // mezitím se datum narození v rodokmenu změnilo
    let mut data = answers_card_data(&s, jan);
    data.events[0].date = "1921".into();
    s.update_person(jan, &data).unwrap();
    s.set_locked(marie, true).unwrap();
    let review = s.answers_review(&a).unwrap();
    let birth = review
        .items
        .iter()
        .find(|i| i.field == "birth_date")
        .unwrap();
    assert!(birth.conflict);
    assert_eq!(birth.current, "1921");
    let marie_item = review
        .items
        .iter()
        .find(|i| i.person == Some(marie))
        .unwrap();
    assert!(marie_item.blocked);
    let all: Vec<String> = review.items.iter().map(|i| i.key.clone()).collect();
    s.apply_answers(&a, &all, "dnes").unwrap();
    let marie_card = s.person_card(marie).unwrap().unwrap();
    assert!(!marie_card.names.iter().any(|n| n.kind == NameKind::Birth));
}

fn answers_card_data(s: &Store, id: PersonId) -> PersonData {
    let card = s.person_card(id).unwrap().unwrap();
    PersonData {
        sex: Some(card.person.sex),
        living: card.person.living,
        names: card.names.clone(),
        events: card
            .events
            .iter()
            .map(|e| EventData {
                id: Some(e.id),
                kind: e.kind.clone(),
                date: e.date.clone(),
                place: e.place.clone(),
                description: e.description.clone(),
                ..Default::default()
            })
            .collect(),
        ..Default::default()
    }
}

#[test]
fn json_file_is_accepted() {
    let (s, [_, _, jan, marie, _]) = family();
    let json = serde_json::to_string(&sample(jan, marie, 1)).unwrap();
    let a = answers::parse(&json).unwrap();
    assert_eq!(a.respondent, "Teta Věra");
    assert!(!s.answers_review(&a).unwrap().items.is_empty());
}

use std::collections::BTreeMap;

fn b64(data: &[u8]) -> String {
    const A: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::new();
    for chunk in data.chunks(3) {
        let n = chunk
            .iter()
            .enumerate()
            .fold(0u32, |n, (i, &b)| n | (b as u32) << (16 - 8 * i));
        for i in 0..4 {
            if i <= chunk.len() {
                out.push(A[(n >> (18 - 6 * i) & 63) as usize] as char);
            } else {
                out.push('=');
            }
        }
    }
    out
}

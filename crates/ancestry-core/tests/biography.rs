//! Životopis ve všech jazycích: věty bez zbylých parametrů a s místními tvary.

use ancestry_core::biography::BiographyOptions;
use ancestry_core::edit::{EventData, PersonData, Relative, RelativeSource};
use ancestry_core::i18n::{Lang, set_language};
use ancestry_core::{Name, NameKind, Sex, Store, UnionKind};

fn data(sex: Sex, given: &str, surname: &str, events: &[(&str, &str, &str)]) -> PersonData {
    PersonData {
        sex: Some(sex),
        names: vec![Name {
            kind: NameKind::Primary,
            given: given.into(),
            surname: surname.into(),
            prefix_title: String::new(),
            suffix_title: String::new(),
        }],
        events: events
            .iter()
            .map(|(kind, date, place)| EventData {
                kind: (*kind).into(),
                date: (*date).into(),
                place: (*place).into(),
                ..Default::default()
            })
            .collect(),
        ..Default::default()
    }
}

#[test]
fn biography_in_every_language() {
    let mut s = Store::in_memory().unwrap();
    let jan = s
        .create_person(&data(
            Sex::Male,
            "Jan",
            "Novák",
            &[
                ("birth", "3.3.1850", "Mirotice"),
                ("baptism", "okolo 1850", ""),
                ("death", "10.5.1922", "Písek"),
            ],
        ))
        .unwrap();
    s.add_relative(
        jan,
        Relative::Partner,
        &RelativeSource::New(data(Sex::Female, "Marie", "Dvořáková", &[])),
    )
    .unwrap();
    let family = s.person_card(jan).unwrap().unwrap().unions[0].family_id;
    s.update_family(
        family,
        UnionKind::Married,
        &[EventData {
            kind: "marriage".into(),
            date: "6.1875".into(),
            ..Default::default()
        }],
    )
    .unwrap();
    s.add_relative(
        jan,
        Relative::Child {
            family: Some(family),
        },
        &RelativeSource::New(data(
            Sex::Female,
            "Anna",
            "Nováková",
            &[("birth", "1876", "")],
        )),
    )
    .unwrap();

    let expected = [
        (
            Lang::Cs,
            "Jan Novák se narodil 3. března 1850 v místě Mirotice.",
        ),
        (
            Lang::Sk,
            "Jan Novák sa narodil 3. marca 1850 v mieste Mirotice.",
        ),
        (Lang::En, "Jan Novák was born on 3 March 1850 in Mirotice."),
        (
            Lang::De,
            "Jan Novák wurde am 3. März 1850 in Mirotice geboren.",
        ),
        (Lang::Fr, "Jan Novák est né le 3 mars 1850 à Mirotice."),
    ];
    let more = [
        (Lang::En, "He married Marie Dvořáková in June 1875."),
        (Lang::De, "Er heiratete im Juni 1875 Marie Dvořáková."),
        (Lang::Fr, "Il a épousé Marie Dvořáková en juin 1875."),
        (
            Lang::En,
            "He died on 10 May 1922 in Písek at the age of 72.",
        ),
        (
            Lang::De,
            "Er starb am 10. Mai 1922 in Písek im Alter von 72 Jahren.",
        ),
        (
            Lang::Fr,
            "Il est décédé le 10 mai 1922 à Písek à l’âge de 72 ans.",
        ),
        (Lang::Cs, "Pokřtěn byl přibližně roku 1850."),
        (Lang::En, "He was baptised about 1850."),
    ];
    for lang in Lang::ALL {
        set_language(lang);
        let bio = s
            .biography(jan, &BiographyOptions::default())
            .unwrap()
            .unwrap();
        let text = bio.paragraphs.join("\n");
        assert!(!text.contains('{'), "{lang:?}: {text}");
        for (l, sentence) in expected.iter().chain(more.iter()) {
            if *l == lang {
                assert!(text.contains(sentence), "{lang:?}: {text}");
            }
        }
        let book = s.family_book(jan, &Default::default()).unwrap().unwrap();
        assert!(!book.title.contains('{'));
    }
    set_language(Lang::Cs);
}

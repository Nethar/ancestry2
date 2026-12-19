//! Změna rodičů jen jedné osobě, nebo i jejím sourozencům (syntetická data).

use atavia_core::{Name, NameKind, PersonData, Relative, RelativeSource, Sex, Store};

fn person(given: &str, surname: &str, sex: Sex) -> PersonData {
    PersonData {
        sex: Some(sex),
        living: true,
        names: vec![Name {
            given: given.into(),
            surname: surname.into(),
            kind: NameKind::Primary,
            ..Default::default()
        }],
        ..Default::default()
    }
}

/// Otec, matka a dvě sestry Helena a Kateřina.
fn sisters(s: &mut Store) -> (i64, i64, i64, i64) {
    let father = s
        .create_person(&person("Jan", "Tajmar", Sex::Male))
        .unwrap();
    let mother = s
        .add_relative(
            father,
            Relative::Partner,
            &RelativeSource::New(person("Anna", "Tajmarová", Sex::Female)),
        )
        .unwrap();
    let family = s.person_card(father).unwrap().unwrap().unions[0].family_id;
    let child = |s: &mut Store, given: &str| {
        s.add_relative(
            father,
            Relative::Child {
                family: Some(family),
            },
            &RelativeSource::New(person(given, "Tajmarová", Sex::Female)),
        )
        .unwrap()
    };
    let helena = child(s, "Helena");
    let katerina = child(s, "Kateřina");
    (father, mother, helena, katerina)
}

fn parents(s: &Store, id: i64) -> (Option<i64>, Option<i64>) {
    let card = s.person_card(id).unwrap().unwrap();
    card.parents
        .first()
        .map(|f| {
            (
                f.father.as_ref().map(|p| p.id),
                f.mother.as_ref().map(|p| p.id),
            )
        })
        .unwrap_or((None, None))
}

#[test]
fn removes_father_from_one_sister_only() {
    let mut s = Store::in_memory().unwrap();
    let (father, mother, helena, katerina) = sisters(&mut s);
    let family = s.person_card(helena).unwrap().unwrap().parents[0].family_id;
    s.remove_parent_of(helena, family, father).unwrap();
    assert_eq!(parents(&s, helena), (None, Some(mother)));
    assert_eq!(parents(&s, katerina), (Some(father), Some(mother)));
    // svazek rodičů zůstal Kateřině, Helena je u matky jako dítě s neznámým otcem
    let mother_card = s.person_card(mother).unwrap().unwrap();
    assert_eq!(mother_card.unions.len(), 2);
    // jedním krokem Zpět je vše jako dřív
    s.undo().unwrap();
    assert_eq!(parents(&s, helena), (Some(father), Some(mother)));
    assert_eq!(s.person_card(mother).unwrap().unwrap().unions.len(), 1);
}

#[test]
fn new_father_for_one_sister_or_for_both() {
    let mut s = Store::in_memory().unwrap();
    let (father, mother, helena, katerina) = sisters(&mut s);
    let family = s.person_card(helena).unwrap().unwrap().parents[0].family_id;
    // otec odebraný oběma (rodina bez otce)
    s.remove_partner(family, father).unwrap();
    assert_eq!(parents(&s, katerina), (None, Some(mother)));

    // nový otec jen Heleně
    let barcal = s
        .add_relative_scoped(
            helena,
            Relative::Parent,
            &RelativeSource::New(person("Jan", "Barcal", Sex::Male)),
            true,
        )
        .unwrap();
    assert_eq!(parents(&s, helena), (Some(barcal), Some(mother)));
    assert_eq!(parents(&s, katerina), (None, Some(mother)));
    s.undo().unwrap();

    // bez volby „jen jí“ ho dostanou obě
    let barcal = s
        .add_relative(
            helena,
            Relative::Parent,
            &RelativeSource::New(person("Jan", "Barcal", Sex::Male)),
        )
        .unwrap();
    assert_eq!(parents(&s, helena), (Some(barcal), Some(mother)));
    assert_eq!(parents(&s, katerina), (Some(barcal), Some(mother)));
}

#[test]
fn only_child_loses_parent_like_before() {
    let mut s = Store::in_memory().unwrap();
    let father = s
        .create_person(&person("Jan", "Tajmar", Sex::Male))
        .unwrap();
    let child = s
        .add_relative(
            father,
            Relative::Child { family: None },
            &RelativeSource::New(person("Helena", "Tajmarová", Sex::Female)),
        )
        .unwrap();
    let mother = s
        .add_relative(
            child,
            Relative::Parent,
            &RelativeSource::New(person("Anna", "Tajmarová", Sex::Female)),
        )
        .unwrap();
    let family = s.person_card(child).unwrap().unwrap().parents[0].family_id;
    s.remove_parent_of(child, family, father).unwrap();
    assert_eq!(parents(&s, child), (None, Some(mother)));
    assert_eq!(s.person_card(mother).unwrap().unwrap().unions.len(), 1);
}

//! Další druhy stromů (Rodina) na syntetických datech.

use ancestry_core::{Name, NameKind, PersonData, Relative, RelativeSource, Sex, Store};

fn person(given: &str, sex: Sex) -> PersonData {
    PersonData {
        sex: Some(sex),
        names: vec![Name {
            given: given.into(),
            surname: "Testovací".into(),
            kind: NameKind::Primary,
            ..Default::default()
        }],
        ..Default::default()
    }
}

fn new(given: &str, sex: Sex) -> RelativeSource {
    RelativeSource::New(person(given, sex))
}

#[test]
fn family_tree_shows_one_union_with_both_sets_of_parents() {
    let mut s = Store::in_memory().unwrap();
    let me = s.create_person(&person("Petr", Sex::Male)).unwrap();
    let father = s
        .add_relative(me, Relative::Parent, &new("Jan", Sex::Male))
        .unwrap();
    let mother = s
        .add_relative(me, Relative::Parent, &new("Marie", Sex::Female))
        .unwrap();
    let grandpa = s
        .add_relative(father, Relative::Parent, &new("Karel", Sex::Male))
        .unwrap();
    let wife = s
        .add_relative(me, Relative::Partner, &new("Eva", Sex::Female))
        .unwrap();
    let wife_father = s
        .add_relative(wife, Relative::Parent, &new("Oto", Sex::Male))
        .unwrap();
    let wife_mother = s
        .add_relative(wife, Relative::Parent, &new("Ida", Sex::Female))
        .unwrap();
    let first = s.person_card(me).unwrap().unwrap().unions[0].family_id;
    let kid = s
        .add_relative(
            me,
            Relative::Child {
                family: Some(first),
            },
            &new("Adam", Sex::Male),
        )
        .unwrap();
    let grandkid = s
        .add_relative(
            kid,
            Relative::Child { family: None },
            &new("Ben", Sex::Male),
        )
        .unwrap();
    let second_wife = s
        .add_relative(me, Relative::Partner, &new("Jana", Sex::Female))
        .unwrap();

    let t = s.family_tree(me, None).unwrap().unwrap();
    assert_eq!(t.family, Some(first));
    assert_eq!(t.unions.len(), 2);
    assert_eq!(t.unions[0].partner.as_ref().unwrap().id, wife);
    assert_eq!(t.unions[1].partner.as_ref().unwrap().id, second_wife);
    let ids: Vec<_> = t.graph.people.iter().map(|p| p.id).collect();
    for id in [me, father, mother, wife, wife_father, wife_mother, kid] {
        assert!(ids.contains(&id), "chybí {id}");
    }
    for id in [grandpa, grandkid, second_wife] {
        assert!(!ids.contains(&id), "navíc {id}");
    }
    // svazek s dětmi a rodiny rodičů obou partnerů
    assert_eq!(t.graph.families.len(), 3);
    let union = t.graph.families.iter().find(|f| f.id == first).unwrap();
    assert_eq!(union.children, [kid]);

    // druhý svazek
    let second = t.unions[1].id;
    let t2 = s.family_tree(me, Some(second)).unwrap().unwrap();
    assert_eq!(t2.family, Some(second));
    let ids: Vec<_> = t2.graph.people.iter().map(|p| p.id).collect();
    assert!(ids.contains(&second_wife) && !ids.contains(&wife));

    // svazek jiné osoby se nepoužije, osoba bez svazku má jen rodiče
    let t3 = s.family_tree(me, Some(9999)).unwrap().unwrap();
    assert_eq!(t3.family, Some(first));
    let alone = s.create_person(&person("Sám", Sex::Male)).unwrap();
    let single = s.family_tree(alone, None).unwrap().unwrap();
    assert_eq!(single.family, None);
    assert_eq!(single.graph.people.len(), 1);
    // otcův svazek s rodiči otce (dědeček) i matky (bez rodičů)
    let up = s.family_tree(father, None).unwrap().unwrap();
    let ids: Vec<_> = up.graph.people.iter().map(|p| p.id).collect();
    assert!(ids.contains(&grandpa) && ids.contains(&mother) && ids.contains(&me));
    assert!(s.family_tree(9999, None).unwrap().is_none());
}

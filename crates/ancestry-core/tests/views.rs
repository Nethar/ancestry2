//! Uložená zobrazení stromů na syntetických datech.

use ancestry_core::{Name, NameKind, PersonData, Relative, RelativeSource, Sex, Store};
use serde_json::json;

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

#[test]
fn views_are_saved_renamed_copied_and_undone() {
    let mut s = Store::in_memory().unwrap();
    let jan = s.create_person(&person("Jan", Sex::Male)).unwrap();
    let data = json!({"version": 1, "boxes": [{"key": "b1", "person": jan, "x": 10, "y": 20}]});
    let id = s.save_view(None, "  Předci  ", &data).unwrap();
    let list = s.views().unwrap();
    assert_eq!(list.len(), 1);
    assert_eq!(list[0].name, "Předci");
    assert_eq!(list[0].people, 1);
    assert_eq!(s.view(id).unwrap().unwrap().data, data);

    let moved = json!({"version": 1, "boxes": [{"key": "b1", "person": jan, "x": 50, "y": 20}]});
    s.save_view(Some(id), "Předci", &moved).unwrap();
    s.rename_view(id, "Moji předci").unwrap();
    let copy = s.copy_view(id, "Kopie").unwrap();
    assert_ne!(copy, id);
    assert_eq!(s.view(copy).unwrap().unwrap().data, moved);
    s.delete_view(id).unwrap();
    assert_eq!(s.views().unwrap().len(), 1);

    // vše jde vrátit krok po kroku
    s.undo().unwrap(); // smazání
    s.undo().unwrap(); // kopie
    assert_eq!(s.views().unwrap().len(), 1);
    s.undo().unwrap(); // přejmenování
    assert_eq!(s.view(id).unwrap().unwrap().name, "Předci");
    s.undo().unwrap(); // posun
    assert_eq!(s.view(id).unwrap().unwrap().data, data);
    s.redo().unwrap();
    assert_eq!(s.view(id).unwrap().unwrap().data, moved);

    assert!(s.save_view(Some(9999), "x", &data).is_err());
}

#[test]
fn view_graph_links_only_present_people() {
    let mut s = Store::in_memory().unwrap();
    let jan = s.create_person(&person("Jan", Sex::Male)).unwrap();
    let marie = s
        .add_relative(
            jan,
            Relative::Partner,
            &RelativeSource::New(person("Marie", Sex::Female)),
        )
        .unwrap();
    let family = s.person_card(jan).unwrap().unwrap().unions[0].family_id;
    let petr = s
        .add_relative(
            jan,
            Relative::Child {
                family: Some(family),
            },
            &RelativeSource::New(person("Petr", Sex::Male)),
        )
        .unwrap();
    let eva = s
        .add_relative(
            jan,
            Relative::Child {
                family: Some(family),
            },
            &RelativeSource::New(person("Eva", Sex::Female)),
        )
        .unwrap();

    // otec a jedno dítě: rodina zůstane, jen s tímto dítětem
    let g = s.view_graph(&[jan, petr]).unwrap();
    assert_eq!(g.people.len(), 2);
    assert_eq!(g.families.len(), 1);
    assert_eq!(g.families[0].partner1.or(g.families[0].partner2), Some(jan));
    assert_eq!(g.families[0].children, vec![petr]);

    // sourozenci bez rodičů nejsou spojeni (rodina nemá partnera v zobrazení)
    let g = s.view_graph(&[petr, eva]).unwrap();
    assert!(g.families.is_empty());

    // osamocená osoba
    let g = s.view_graph(&[marie]).unwrap();
    assert!(g.families.is_empty());

    // neexistující osoba se přeskočí
    let g = s.view_graph(&[jan, marie, 12345]).unwrap();
    assert_eq!(g.people.len(), 2);
    assert_eq!(g.families.len(), 1);
}

#[test]
fn views_survive_save_as() {
    let dir = std::env::temp_dir().join(format!("anc-views-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("strom.ancestry");
    let mut s = Store::in_memory().unwrap();
    let jan = s.create_person(&person("Jan", Sex::Male)).unwrap();
    let data = json!({"boxes": [{"person": jan, "x": 1, "y": 2}]});
    s.save_view(None, "Pohled", &data).unwrap();
    s.save_as(&path).unwrap();
    let s2 = Store::open(&path).unwrap();
    assert_eq!(s2.views().unwrap()[0].name, "Pohled");
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn deleted_person_leaves_views_and_new_person_does_not_appear() {
    let mut s = Store::in_memory().unwrap();
    let jan = s.create_person(&person("Jan", Sex::Male)).unwrap();
    let petr = s.create_person(&person("Petr", Sex::Male)).unwrap();
    let data = json!({"version": 1, "boxes": [
        {"key": "b1", "person": jan, "x": 0, "y": 0},
        {"key": "b2", "person": petr, "x": 200, "y": 0}
    ], "comments": [{"key": "c1", "text": "Poznámka", "x": 0, "y": 100}]});
    let id = s.save_view(None, "Bratři", &data).unwrap();

    s.delete_person(petr).unwrap();
    let after = s.view(id).unwrap().unwrap().data;
    assert_eq!(after["boxes"].as_array().unwrap().len(), 1);
    assert_eq!(after["comments"], data["comments"]);
    assert_eq!(s.views().unwrap()[0].people, 1);

    // nová osoba může dostat číslo smazané, do zobrazení se ale nedostane
    let novy = s.create_person(&person("Nový", Sex::Male)).unwrap();
    let after = s.view(id).unwrap().unwrap().data;
    assert!(
        after["boxes"]
            .as_array()
            .unwrap()
            .iter()
            .all(|b| b["person"] != json!(novy))
    );

    // Zpět vrátí osobu i do zobrazení
    s.undo().unwrap();
    s.undo().unwrap();
    assert_eq!(s.view(id).unwrap().unwrap().data, data);
}

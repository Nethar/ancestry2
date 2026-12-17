//! Překlad textů jádra; chybějící klíče se vezmou z češtiny (`cs.rs`).

pub const TEXTS: &[(&str, &str)] = &[
    // sloučení osob a možné duplicity
    (
        "duplicates.reason.name_variant",
        "wariant imienia {a} = {b}",
    ),
    ("duplicates.reason.similar_surname", "podobne nazwisko"),
    ("duplicates.reason.same_name", "to samo imię i nazwisko"),
    ("duplicates.reason.birth_date", "ta sama data urodzenia"),
    ("duplicates.reason.birth_year", "urodzenie około {year}"),
    ("duplicates.reason.death_date", "ta sama data zgonu"),
    ("duplicates.reason.death_year", "zgon około {year}"),
    ("duplicates.reason.birth_place", "to samo miejsce urodzenia"),
    ("duplicates.reason.same_parents", "ci sami rodzice"),
    (
        "duplicates.reason.parent_names",
        "rodzice o tych samych imionach",
    ),
    ("duplicates.reason.same_partner", "ten sam małżonek"),
    ("duplicates.reason.same_children", "te same dzieci"),
    (
        "duplicates.same_person",
        "Nie można scalić osoby z nią samą.",
    ),
    ("duplicates.union_with", "Związek z osobą {name}"),
    ("duplicates.field.id", "Identyfikator"),
    ("duplicates.field.parents", "Rodzice"),
    ("duplicates.field.partners", "Małżonkowie"),
    ("duplicates.field.children", "Dzieci"),
    (
        "history.not_duplicate",
        "oznaczenie „to nie ta sama osoba”: {names}",
    ),
    (
        "history.merge_persons",
        "scalenie osoby {remove} z osobą {keep}",
    ),
];

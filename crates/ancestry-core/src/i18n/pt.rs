//! Překlad textů jádra; chybějící klíče se vezmou z češtiny (`cs.rs`).

pub const TEXTS: &[(&str, &str)] = &[
    // sloučení osob a možné duplicity
    (
        "duplicates.reason.name_variant",
        "variante do nome {a} = {b}",
    ),
    ("duplicates.reason.similar_surname", "apelido semelhante"),
    ("duplicates.reason.same_name", "mesmo nome"),
    ("duplicates.reason.birth_date", "mesma data de nascimento"),
    (
        "duplicates.reason.birth_year",
        "nascido(a) por volta de {year}",
    ),
    ("duplicates.reason.death_date", "mesma data de óbito"),
    (
        "duplicates.reason.death_year",
        "falecido(a) por volta de {year}",
    ),
    ("duplicates.reason.birth_place", "mesmo local de nascimento"),
    ("duplicates.reason.same_parents", "mesmos pais"),
    ("duplicates.reason.parent_names", "pais com os mesmos nomes"),
    ("duplicates.reason.same_partner", "mesmo cônjuge"),
    ("duplicates.reason.same_children", "mesmos filhos"),
    (
        "duplicates.same_person",
        "Não é possível fundir uma pessoa consigo mesma.",
    ),
    ("duplicates.union_with", "União com {name}"),
    ("duplicates.field.id", "Identificador"),
    ("duplicates.field.parents", "Pais"),
    ("duplicates.field.partners", "Cônjuges"),
    ("duplicates.field.children", "Filhos"),
    (
        "history.not_duplicate",
        "marcadas como pessoas diferentes: {names}",
    ),
    ("history.merge_persons", "fusão de {remove} em {keep}"),
];

//! Společný podklad exportů: vybrané osoby s kartami, výběr podle skupin
//! a řazení podle české abecedy.

use std::cmp::Ordering;
use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::card::PersonCard;
use crate::model::{PersonId, PersonSummary};
use crate::store::{Store, StoreError};

/// Které osoby exportovat podle skupin (jako „groupsOnly“ a „groupsHide“ v Ancestry2HTML
/// a „jen aktivní skupina“ v exportu TXT Ancestry 1).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Selection {
    /// Jen osoby z některé z těchto skupin (prázdné = všechny osoby).
    pub groups_only: Vec<String>,
    /// Osoby z těchto skupin vynechat.
    pub groups_hide: Vec<String>,
}

impl Selection {
    pub fn includes(&self, groups: &[String]) -> bool {
        let has = |list: &[String]| groups.iter().any(|g| list.iter().any(|x| x == g));
        (self.groups_only.is_empty() || has(&self.groups_only)) && !has(&self.groups_hide)
    }
}

/// Osoba v exportu.
pub(crate) struct Entry {
    pub summary: PersonSummary,
    pub card: PersonCard,
}

/// Vybrané osoby v pořadí podle příjmení a jména.
pub(crate) struct Dataset {
    pub people: Vec<Entry>,
    /// Identifikátory všech osob rodokmenu (i nevybraných), pro sloupce ID otce apod.
    pub idents: HashMap<PersonId, String>,
}

impl Dataset {
    pub fn load(store: &Store, selection: &Selection) -> Result<Self, StoreError> {
        let summaries = store.person_summaries()?;
        let idents = summaries.iter().map(|s| (s.id, s.ident.clone())).collect();
        let mut people = Vec::new();
        for summary in summaries {
            let Some(card) = store.person_card(summary.id)? else {
                continue;
            };
            if selection.includes(&card.groups) {
                people.push(Entry { summary, card });
            }
        }
        people.sort_by(|a, b| {
            cmp_cs(surname_of(&a.summary), surname_of(&b.summary))
                .then_with(|| cmp_cs(&a.summary.given, &b.summary.given))
                .then_with(|| a.summary.birth_sort.cmp(&b.summary.birth_sort))
                .then_with(|| a.summary.id.cmp(&b.summary.id))
        });
        Ok(Self { people, idents })
    }
}

/// Příjmení pro řazení: současné, jinak rodné.
pub(crate) fn surname_of(s: &PersonSummary) -> &str {
    if s.surname.trim().is_empty() {
        &s.birth_surname
    } else {
        &s.surname
    }
}

/// Názvy skupin v rodokmenu (pro výběr osob k exportu).
pub fn group_names(store: &Store) -> Result<Vec<String>, StoreError> {
    let mut stmt = store
        .conn
        .prepare("SELECT DISTINCT name FROM person_group ORDER BY name COLLATE NOCASE")?;
    let names = stmt
        .query_map([], |r| r.get(0))?
        .collect::<Result<Vec<String>, _>>()?;
    Ok(names)
}

// ── česká abeceda ──

/// Pořadí písmene v české abecedě a příznak diakritiky (rozlišuje se až druhotně).
/// „ch“ se řadí za „h“; č, ř, š, ž jsou samostatná písmena.
fn letters(s: &str) -> Vec<(u32, u32)> {
    let lower: Vec<char> = s.to_lowercase().chars().collect();
    let mut out = Vec::with_capacity(lower.len());
    let mut i = 0;
    while i < lower.len() {
        let c = lower[i];
        if c == 'c' && lower.get(i + 1) == Some(&'h') {
            out.push((('h' as u32) * 4 + 2, 0));
            i += 2;
            continue;
        }
        let (base, primary_extra, accent) = match c {
            'á' => ('a', 0, 1),
            'ä' => ('a', 0, 2),
            'č' => ('c', 1, 0),
            'ď' => ('d', 0, 1),
            'é' => ('e', 0, 1),
            'ě' => ('e', 0, 2),
            'ë' => ('e', 0, 3),
            'í' => ('i', 0, 1),
            'ň' => ('n', 0, 1),
            'ó' => ('o', 0, 1),
            'ö' => ('o', 0, 2),
            'ř' => ('r', 1, 0),
            'š' => ('s', 1, 0),
            'ť' => ('t', 0, 1),
            'ú' => ('u', 0, 1),
            'ů' => ('u', 0, 2),
            'ü' => ('u', 0, 3),
            'ý' => ('y', 0, 1),
            'ž' => ('z', 1, 0),
            other => (other, 0, 0),
        };
        out.push(((base as u32) * 4 + primary_extra, accent));
        i += 1;
    }
    out
}

/// Porovnání textů podle české abecedy (bez ohledu na velikost písmen).
pub fn cmp_cs(a: &str, b: &str) -> Ordering {
    let (la, lb) = (letters(a), letters(b));
    let primary = |l: &[(u32, u32)]| l.iter().map(|x| x.0).collect::<Vec<_>>();
    primary(&la)
        .cmp(&primary(&lb))
        .then_with(|| {
            la.iter()
                .map(|x| x.1)
                .collect::<Vec<_>>()
                .cmp(&lb.iter().map(|x| x.1).collect())
        })
        .then_with(|| a.cmp(b))
}

/// První písmeno pro rejstřík (A, B, Č, Ch …).
pub fn initial_cs(s: &str) -> String {
    let t = s.trim();
    let mut chars = t.chars();
    let Some(first) = chars.next() else {
        return "?".into();
    };
    let up = first.to_uppercase().collect::<String>();
    if first.eq_ignore_ascii_case(&'c') && chars.next().is_some_and(|c| c == 'h' || c == 'H') {
        return "Ch".into();
    }
    match up.as_str() {
        "Á" | "Ä" => "A".into(),
        "Ď" => "D".into(),
        "É" | "Ě" | "Ë" => "E".into(),
        "Í" => "I".into(),
        "Ň" => "N".into(),
        "Ó" | "Ö" => "O".into(),
        "Ť" => "T".into(),
        "Ú" | "Ů" | "Ü" => "U".into(),
        "Ý" => "Y".into(),
        _ if first.is_alphabetic() => up,
        _ => "#".into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn czech_order() {
        let mut v = vec![
            "Chalupa", "Čapek", "Cibulka", "Hrubý", "Řezník", "Rada", "Ábel", "Adam",
        ];
        v.sort_by(|a, b| cmp_cs(a, b));
        assert_eq!(
            v,
            [
                "Ábel", "Adam", "Cibulka", "Čapek", "Hrubý", "Chalupa", "Rada", "Řezník"
            ]
        );
        assert_eq!(initial_cs("chalupa"), "Ch");
        assert_eq!(initial_cs("Čapek"), "Č");
        assert_eq!(initial_cs("Ábel"), "A");
        assert_eq!(initial_cs(""), "?");
    }

    #[test]
    fn selection_by_groups() {
        let s = Selection {
            groups_only: vec!["Rod A".into()],
            groups_hide: vec!["Skrytí".into()],
        };
        assert!(s.includes(&["Rod A".into()]));
        assert!(!s.includes(&["Rod B".into()]));
        assert!(!s.includes(&["Rod A".into(), "Skrytí".into()]));
        assert!(Selection::default().includes(&[]));
    }
}

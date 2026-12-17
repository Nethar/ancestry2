//! Kontrola smysluplnosti údajů: nerozpoznaná nebo nemožná data a časové
//! rozpory (úmrtí před narozením, rodič mladší než dítě …).
//!
//! Data bývají neúplná nebo přibližná, proto se každé převádí na rozmezí
//! nejdřívějšího a nejpozdějšího možného dne a upozornění vzniká jen tehdy,
//! když si rozmezí odporují s jistotou.

use serde::{Deserialize, Serialize};

use crate::card::PersonRef;
use crate::date::{DateQualifier, GenDate, PartialDate};
use crate::edit::{EventData, PersonData, Relative};
use crate::model::{FamilyId, PersonId};
use crate::store::{Store, StoreError};

/// Upozornění pro formulář. `event` je pořadí události ve formuláři, ke které patří.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Warning {
    pub event: Option<usize>,
    pub message: String,
}

/// Rozmezí možných dnů (klíče `rrrrmmdd`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Span {
    min: i64,
    max: i64,
}

const YEAR: i64 = 10_000;

fn day_key(y: i32, m: u8, d: u8) -> i64 {
    y as i64 * YEAR + m as i64 * 100 + d as i64
}

fn days_in_month(year: i32, month: u8) -> u8 {
    match month {
        2 if (year % 4 == 0 && year % 100 != 0) || year % 400 == 0 => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

fn partial_span(d: &PartialDate) -> Span {
    match (d.month, d.day) {
        (Some(m), Some(day)) => Span {
            min: day_key(d.year, m, day),
            max: day_key(d.year, m, day),
        },
        (Some(m), None) => Span {
            min: day_key(d.year, m, 1),
            max: day_key(d.year, m, 31),
        },
        _ => Span {
            min: day_key(d.year, 1, 1),
            max: day_key(d.year, 12, 31),
        },
    }
}

fn span(date: &GenDate) -> Option<Span> {
    const OPEN_MIN: i64 = i64::MIN / 2;
    const OPEN_MAX: i64 = i64::MAX / 2;
    match date {
        GenDate::Single { date, qualifier } => {
            let s = partial_span(date);
            Some(match qualifier {
                DateQualifier::Exact | DateQualifier::Calculated => s,
                DateQualifier::About | DateQualifier::Estimated => Span {
                    min: s.min - 10 * YEAR,
                    max: s.max + 10 * YEAR,
                },
                DateQualifier::Before => Span {
                    min: OPEN_MIN,
                    max: s.max,
                },
                DateQualifier::After => Span {
                    min: s.min,
                    max: OPEN_MAX,
                },
            })
        }
        GenDate::Between { from, to } => Some(Span {
            min: partial_span(from).min,
            max: partial_span(to).max,
        }),
        GenDate::Period { from, to } => Some(Span {
            min: from.map_or(OPEN_MIN, |d| partial_span(&d).min),
            max: to.map_or(OPEN_MAX, |d| partial_span(&d).max),
        }),
        GenDate::Text(_) => None,
    }
}

fn text_span(text: &str) -> Option<Span> {
    GenDate::parse_legacy(text).as_ref().and_then(span)
}

/// Dnešní datum jako klíč `rrrrmmdd`.
fn today() -> i64 {
    let iso = crate::edit::now_iso();
    let n = |r: std::ops::Range<usize>| iso[r].parse::<i64>().unwrap_or(0);
    n(0..4) * YEAR + n(5..7) * 100 + n(8..10)
}

/// Zkontroluje zápis jednoho data. Vrací popis problému, nebo `None`.
pub fn check_date(text: &str) -> Option<String> {
    let date = GenDate::parse_legacy(text)?;
    if let GenDate::Text(_) = date {
        return Some(format!(
            "Datum „{}“ program nerozumí, uloží se jen jako text. Pište např. 12.3.1890, 3.1890, 1890, okolo 1890, před 1890, mezi 1880 a 1890.",
            text.trim()
        ));
    }
    let parts: Vec<PartialDate> = match &date {
        GenDate::Single { date, .. } => vec![*date],
        GenDate::Between { from, to } => vec![*from, *to],
        GenDate::Period { from, to } => from.iter().chain(to.iter()).copied().collect(),
        GenDate::Text(_) => vec![],
    };
    for d in &parts {
        if let (Some(m), Some(day)) = (d.month, d.day)
            && day > days_in_month(d.year, m)
        {
            return Some(format!("Den {day}.{m}.{} neexistuje.", d.year));
        }
        if d.year < 1000 {
            return Some(format!(
                "Rok {} je neobvykle dávno. Nechybí v datu číslice?",
                d.year
            ));
        }
    }
    if let Some(s) = span(&date)
        && s.min > today()
    {
        return Some("Datum je v budoucnosti.".into());
    }
    if let GenDate::Between { from, to } = &date
        && partial_span(from).min > partial_span(to).max
    {
        return Some("V rozmezí je pozdější datum uvedeno jako první.".into());
    }
    None
}

/// Narození a úmrtí osoby (s náhradou křtem a pohřbem).
struct Life {
    birth: Option<Span>,
    death: Option<Span>,
}

fn life_from_events(events: &[EventData]) -> (Life, [Option<usize>; 2]) {
    let find = |kinds: &[&str]| {
        kinds.iter().find_map(|k| {
            events
                .iter()
                .enumerate()
                .find(|(_, e)| e.kind == *k)
                .and_then(|(i, e)| text_span(&e.date).map(|s| (i, s)))
        })
    };
    let birth = find(&["birth", "baptism"]);
    let death = find(&["death", "burial"]);
    (
        Life {
            birth: birth.map(|b| b.1),
            death: death.map(|d| d.1),
        },
        [birth.map(|b| b.0), death.map(|d| d.0)],
    )
}

fn life_from_ref(r: &PersonRef) -> Life {
    Life {
        birth: r.birth.as_deref().and_then(text_span),
        death: r.death.as_deref().and_then(text_span),
    }
}

/// `a` určitě nastalo dřív než `b` (o víc než `gap` let).
fn surely_before(a: Option<Span>, b: Option<Span>, gap_years: i64) -> bool {
    matches!((a, b), (Some(a), Some(b)) if a.max + gap_years * YEAR < b.min)
}

fn name(r: &PersonRef) -> String {
    if r.name.is_empty() {
        "(bez jména)".into()
    } else {
        r.name.clone()
    }
}

/// Kontroly vztahu rodič – dítě.
fn parent_child(
    parent: &Life,
    child: &Life,
    parent_label: &str,
    female: bool,
    out: &mut Vec<String>,
) {
    if surely_before(child.birth, parent.birth, 0) {
        out.push(format!(
            "{parent_label} se narodil(a) až po narození dítěte."
        ));
    } else if surely_before(child.birth, parent.birth, -12) {
        out.push(format!(
            "{parent_label} by při narození dítěte měl(a) méně než 12 let."
        ));
    }
    if surely_before(parent.birth, child.birth, if female { 55 } else { 80 }) {
        out.push(format!(
            "{parent_label} by při narození dítěte byl(a) starší než {} let.",
            if female { 55 } else { 80 }
        ));
    }
    // Otec mohl zemřít až devět měsíců před narozením dítěte.
    if surely_before(parent.death, child.birth, if female { 0 } else { 1 }) {
        out.push(format!("{parent_label} zemřel(a) před narozením dítěte."));
    }
}

impl Store {
    /// Upozornění k údajům osoby z formuláře. `id` je `None` u nové osoby;
    /// `relative` říká, jak bude nová osoba připojena (k osobě `anchor`).
    pub fn check_person(
        &self,
        id: Option<PersonId>,
        data: &PersonData,
        relative: Option<(PersonId, Relative)>,
    ) -> Result<Vec<Warning>, StoreError> {
        let mut out = Vec::new();
        for (i, e) in data.events.iter().enumerate() {
            if let Some(m) = check_date(&e.date) {
                out.push(Warning {
                    event: Some(i),
                    message: m,
                });
            }
        }
        let (life, [birth_ix, death_ix]) = life_from_events(&data.events);
        if surely_before(life.death, life.birth, 0) {
            out.push(Warning {
                event: death_ix,
                message: "Úmrtí je dřív než narození.".into(),
            });
        } else if surely_before(life.birth, life.death, 120) {
            out.push(Warning {
                event: death_ix,
                message: "Osoba by se dožila víc než 120 let.".into(),
            });
        }
        for (i, e) in data
            .events
            .iter()
            .enumerate()
            .filter(|(_, e)| e.kind == "burial")
        {
            let s = text_span(&e.date);
            let death = data
                .events
                .iter()
                .find(|e| e.kind == "death")
                .and_then(|e| text_span(&e.date));
            if surely_before(s, death, 0) {
                out.push(Warning {
                    event: Some(i),
                    message: "Pohřeb je dřív než úmrtí.".into(),
                });
            }
        }
        for (i, e) in data
            .events
            .iter()
            .enumerate()
            .filter(|(_, e)| e.kind == "baptism")
        {
            let birth = data
                .events
                .iter()
                .find(|e| e.kind == "birth")
                .and_then(|e| text_span(&e.date));
            if surely_before(text_span(&e.date), birth, 0) {
                out.push(Warning {
                    event: Some(i),
                    message: "Křest je dřív než narození.".into(),
                });
            }
        }
        if life.death.is_none()
            && data.living
            && surely_before(
                life.birth,
                Some(Span {
                    min: today(),
                    max: today(),
                }),
                110,
            )
        {
            out.push(Warning {
                event: birth_ix,
                message: "Osoba je označena jako žijící, ale narodila se před více než 110 lety."
                    .into(),
            });
        }

        let female = data.sex == Some(crate::model::Sex::Female);
        let mut rel = Vec::new();
        if let Some(card) = id.map(|id| self.person_card(id)).transpose()?.flatten() {
            for fam in &card.parents {
                if let Some(f) = &fam.father {
                    parent_child(
                        &life_from_ref(f),
                        &life,
                        &format!("Otec {}", name(f)),
                        false,
                        &mut rel,
                    );
                }
                if let Some(m) = &fam.mother {
                    parent_child(
                        &life_from_ref(m),
                        &life,
                        &format!("Matka {}", name(m)),
                        true,
                        &mut rel,
                    );
                }
            }
            for u in &card.unions {
                for c in &u.children {
                    let mut msgs = Vec::new();
                    parent_child(&life, &life_from_ref(c), "Tato osoba", female, &mut msgs);
                    rel.extend(
                        msgs.into_iter()
                            .map(|m| format!("{} (dítě {})", m, name(c))),
                    );
                }
            }
        } else if let Some((anchor, relation)) = relative {
            let anchor_ref = self.person_ref(anchor)?;
            if let Some(a) = &anchor_ref {
                match relation {
                    Relative::Parent => {
                        parent_child(&life, &life_from_ref(a), "Nový rodič", female, &mut rel)
                    }
                    Relative::Child { family } => {
                        let a_female = a.sex == crate::model::Sex::Female;
                        parent_child(&life_from_ref(a), &life, &name(a), a_female, &mut rel);
                        if let Some(f) = family {
                            for p in self
                                .family_partners(f)?
                                .into_iter()
                                .filter(|p| p.id != a.id)
                            {
                                let p_female = p.sex == crate::model::Sex::Female;
                                parent_child(
                                    &life_from_ref(&p),
                                    &life,
                                    &name(&p),
                                    p_female,
                                    &mut rel,
                                );
                            }
                        }
                    }
                    Relative::HalfSibling { parent } => {
                        if let Some(p) = self.person_ref(parent)? {
                            let p_female = p.sex == crate::model::Sex::Female;
                            parent_child(&life_from_ref(&p), &life, &name(&p), p_female, &mut rel);
                        }
                    }
                    Relative::Partner | Relative::Sibling => {}
                }
            }
        }
        out.extend(rel.into_iter().map(|message| Warning {
            event: None,
            message,
        }));
        Ok(out)
    }

    /// Upozornění k událostem svazku (datum sňatku proti životům partnerů).
    pub fn check_family(
        &self,
        family: FamilyId,
        events: &[EventData],
    ) -> Result<Vec<Warning>, StoreError> {
        let partners = self.family_partners(family)?;
        let mut out = Vec::new();
        for (i, e) in events.iter().enumerate() {
            if let Some(m) = check_date(&e.date) {
                out.push(Warning {
                    event: Some(i),
                    message: m,
                });
                continue;
            }
            let s = text_span(&e.date);
            for p in &partners {
                let life = life_from_ref(p);
                if surely_before(s, life.birth, 0) {
                    out.push(Warning {
                        event: Some(i),
                        message: format!("{} se v té době ještě nenarodil(a).", name(p)),
                    });
                } else if surely_before(s, life.birth, -12) {
                    out.push(Warning {
                        event: Some(i),
                        message: format!("{} by měl(a) méně než 12 let.", name(p)),
                    });
                }
                if surely_before(life.death, s, 0) {
                    out.push(Warning {
                        event: Some(i),
                        message: format!("{} v té době už nežil(a).", name(p)),
                    });
                }
            }
        }
        Ok(out)
    }

    fn family_partners(&self, family: FamilyId) -> Result<Vec<PersonRef>, StoreError> {
        let ids: Vec<Option<PersonId>> = self.conn.query_row(
            "SELECT partner1, partner2 FROM family WHERE id = ?1",
            [family],
            |r| Ok(vec![r.get(0)?, r.get(1)?]),
        )?;
        let mut out = Vec::new();
        for id in ids.into_iter().flatten() {
            if let Some(r) = self.person_ref(id)? {
                out.push(r);
            }
        }
        Ok(out)
    }

    /// Všechna místa v rodokmenu, nejpoužívanější první (pro nabídku při psaní).
    pub fn place_names(&self) -> Result<Vec<String>, StoreError> {
        let mut stmt = self.conn.prepare(
            "SELECT p.name FROM place p LEFT JOIN event e ON e.place_id = p.id
             GROUP BY p.id ORDER BY count(e.id) DESC, p.name COLLATE NOCASE",
        )?;
        let names = stmt
            .query_map([], |r| r.get(0))?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(names)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn date_checks() {
        assert!(check_date("12.3.1890").is_none());
        assert!(check_date("okolo 1890").is_none());
        assert!(check_date("").is_none());
        assert!(check_date("148.").unwrap().contains("Rok 148"));
        assert!(check_date("31.2.1890").unwrap().contains("neexistuje"));
        assert!(check_date("29.2.1896").is_none());
        assert!(check_date("29.2.1900").is_some());
        assert!(check_date("za Rakouska").unwrap().contains("nerozumí"));
        assert!(check_date("3000").unwrap().contains("budoucnosti"));
        assert!(check_date("mezi 1900 a 1890").unwrap().contains("rozmezí"));
    }

    #[test]
    fn approximate_dates_do_not_conflict() {
        // okolo 1890 může být i 1885
        assert!(!surely_before(
            text_span("1886"),
            text_span("okolo 1890"),
            0
        ));
        assert!(surely_before(text_span("1870"), text_span("1890"), 0));
        assert!(!surely_before(text_span("1890"), text_span("1890"), 0));
        assert!(!surely_before(text_span("před 1890"), text_span("1880"), 0));
    }
}

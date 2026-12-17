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

/// Meze kontrol, které si uživatel může nastavit (v Ancestry 1 „Nastavení → Meze“).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct CheckLimits {
    /// Rok, před kterým je datum podezřele dávno (nechybí číslice?).
    pub min_year: i32,
    /// Rok, po kterém je datum podezřelé; `None` = upozornit jen na budoucnost.
    pub max_year: Option<i32>,
    /// Nejvyšší věk, kterého se osoba může dožít.
    pub max_age: i64,
    /// Nejnižší věk rodiče při narození dítěte (a partnera při sňatku).
    pub min_parent_age: i64,
    /// Nejvyšší věk matky při narození dítěte.
    pub max_mother_age: i64,
    /// Nejvyšší věk otce při narození dítěte.
    pub max_father_age: i64,
    /// Upozornit, když otec zemřel víc než rok před narozením dítěte.
    pub father_death: bool,
}

impl Default for CheckLimits {
    fn default() -> Self {
        CheckLimits {
            min_year: 1000,
            max_year: None,
            max_age: 120,
            min_parent_age: 12,
            max_mother_age: 55,
            max_father_age: 80,
            father_death: true,
        }
    }
}

static LIMITS: std::sync::RwLock<CheckLimits> = std::sync::RwLock::new(CheckLimits {
    min_year: 1000,
    max_year: None,
    max_age: 120,
    min_parent_age: 12,
    max_mother_age: 55,
    max_father_age: 80,
    father_death: true,
});

/// Nastaví meze kontrol pro celý program (z nastavení uživatele).
pub fn set_check_limits(limits: CheckLimits) {
    *LIMITS.write().unwrap_or_else(|e| e.into_inner()) = limits;
}

/// Platné meze kontrol.
pub fn check_limits() -> CheckLimits {
    *LIMITS.read().unwrap_or_else(|e| e.into_inner())
}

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

/// Rozmezí možných dnů data jako klíče `rrrrmmdd` (pro hledání v datech).
pub(crate) fn date_span(date: &GenDate) -> Option<(i64, i64)> {
    span(date).map(|s| (s.min, s.max))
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
    check_date_with(text, &check_limits())
}

/// Kontrola zápisu data se zadanými mezemi.
pub fn check_date_with(text: &str, limits: &CheckLimits) -> Option<String> {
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
        if d.year < limits.min_year {
            return Some(format!(
                "Rok {} je neobvykle dávno. Nechybí v datu číslice?",
                d.year
            ));
        }
        if limits.max_year.is_some_and(|max| d.year > max) {
            return Some(format!("Rok {} je za nastavenou mezí.", d.year));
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
    parent_child_with(parent, child, parent_label, female, &check_limits(), out)
}

fn parent_child_with(
    parent: &Life,
    child: &Life,
    parent_label: &str,
    female: bool,
    limits: &CheckLimits,
    out: &mut Vec<String>,
) {
    let min_age = limits.min_parent_age;
    if surely_before(child.birth, parent.birth, 0) {
        out.push(format!(
            "{parent_label} se narodil(a) až po narození dítěte."
        ));
    } else if min_age > 0 && surely_before(child.birth, parent.birth, -min_age) {
        out.push(format!(
            "{parent_label} by při narození dítěte měl(a) méně než {min_age} let."
        ));
    }
    let max_age = if female {
        limits.max_mother_age
    } else {
        limits.max_father_age
    };
    if surely_before(parent.birth, child.birth, max_age) {
        out.push(format!(
            "{parent_label} by při narození dítěte byl(a) starší než {max_age} let."
        ));
    }
    // Otec mohl zemřít až devět měsíců před narozením dítěte.
    if (female || limits.father_death)
        && surely_before(parent.death, child.birth, if female { 0 } else { 1 })
    {
        out.push(format!("{parent_label} zemřel(a) před narozením dítěte."));
    }
}

/// Od kolika let věku je „žijící“ osoba podezřelá (o něco méně než nejvyšší věk).
fn living_limit(limits: &CheckLimits) -> i64 {
    (limits.max_age - 10).max(1)
}

/// Kontroly údajů jedné osoby bez ohledu na příbuzné (data, pořadí událostí, věk).
fn own_checks(data: &PersonData) -> Vec<Warning> {
    own_checks_with(data, &check_limits())
}

fn own_checks_with(data: &PersonData, limits: &CheckLimits) -> Vec<Warning> {
    let mut out = Vec::new();
    for (i, e) in data.events.iter().enumerate() {
        if let Some(m) = check_date_with(&e.date, limits) {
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
    } else if surely_before(life.birth, life.death, limits.max_age) {
        out.push(Warning {
            event: death_ix,
            message: format!("Osoba by se dožila víc než {} let.", limits.max_age),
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
            living_limit(limits),
        )
    {
        out.push(Warning {
            event: birth_ix,
            message: format!(
                "Osoba je označena jako žijící, ale narodila se před více než {} lety.",
                living_limit(limits)
            ),
        });
    }
    out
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
        let mut out = own_checks(data);
        let (life, _) = life_from_events(&data.events);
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
        let min_age = check_limits().min_parent_age;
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
                } else if min_age > 0 && surely_before(s, life.birth, -min_age) {
                    out.push(Warning {
                        event: Some(i),
                        message: format!("{} by měl(a) méně než {min_age} let.", name(p)),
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

/// Problém nalezený při kontrole celého rodokmenu.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TreeIssue {
    pub person: PersonRef,
    /// Druh problému: `date` (zápis data), `life` (údaje osoby), `parents` (rodiče a děti),
    /// `union` (svazek), `name` (jméno), `duplicate` (možná dvakrát zapsaná osoba),
    /// `cycle` (osoba je sama sobě předkem).
    pub kind: String,
    pub message: String,
}

fn event_label(kind: &str) -> &str {
    match kind {
        "birth" => "Narození",
        "baptism" => "Křest",
        "death" => "Úmrtí",
        "burial" => "Pohřeb",
        "marriage" => "Sňatek",
        "divorce" => "Rozvod",
        "residence" => "Bydliště",
        "occupation" => "Povolání",
        "education" => "Vzdělání",
        other => other,
    }
}

impl Store {
    /// Kontrola celého rodokmenu: nesprávná data, časové rozpory u osob, rodičů
    /// a svazků, osoby bez jména, možné duplicity a chybné propojení předků.
    pub fn check_tree(&self) -> Result<Vec<TreeIssue>, StoreError> {
        use std::collections::{BTreeMap, HashMap, HashSet};

        let mut people: BTreeMap<PersonId, (crate::model::Sex, bool)> = BTreeMap::new();
        {
            let mut stmt = self.conn.prepare("SELECT id, sex, living FROM person")?;
            for row in stmt.query_map([], |r| {
                Ok((
                    r.get::<_, PersonId>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, bool>(2)?,
                ))
            })? {
                let (id, sex, living) = row?;
                people.insert(id, (crate::model::Sex::from_code(&sex), living));
            }
        }
        let mut names: HashMap<PersonId, String> = HashMap::new();
        {
            let mut stmt = self.conn.prepare(
                "SELECT person_id, trim(given || ' ' || surname) FROM person_name
                 ORDER BY person_id, kind <> 'primary', position",
            )?;
            for row in stmt.query_map([], |r| {
                Ok((r.get::<_, PersonId>(0)?, r.get::<_, String>(1)?))
            })? {
                let (id, n) = row?;
                if !n.is_empty() {
                    names.entry(id).or_insert(n);
                }
            }
        }
        let name_of = |id: PersonId| {
            names
                .get(&id)
                .cloned()
                .unwrap_or_else(|| "(bez jména)".into())
        };
        let mut events: HashMap<PersonId, Vec<EventData>> = HashMap::new();
        {
            let mut stmt = self.conn.prepare(
                "SELECT person_id, kind, date_text FROM event
                 WHERE person_id IS NOT NULL ORDER BY person_id, is_primary DESC, id",
            )?;
            for row in stmt.query_map([], |r| {
                Ok((
                    r.get::<_, PersonId>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, String>(2)?,
                ))
            })? {
                let (id, kind, date) = row?;
                events.entry(id).or_default().push(EventData {
                    kind,
                    date,
                    ..Default::default()
                });
            }
        }

        let min_age = check_limits().min_parent_age;
        let mut issues: Vec<(PersonId, &str, String)> = Vec::new();
        let mut lives: HashMap<PersonId, Life> = HashMap::new();
        let no_events = Vec::new();
        for (&id, &(sex, living)) in &people {
            let evs = events.get(&id).unwrap_or(&no_events);
            let data = PersonData {
                sex: Some(sex),
                living,
                events: evs.clone(),
                ..Default::default()
            };
            for w in own_checks(&data) {
                match w.event.and_then(|i| evs.get(i)) {
                    Some(e) if check_date(&e.date).is_some() => issues.push((
                        id,
                        "date",
                        format!("{}: {}", event_label(&e.kind), w.message),
                    )),
                    _ => issues.push((id, "life", w.message)),
                }
            }
            if !names.contains_key(&id) {
                issues.push((id, "name", "Osoba nemá vyplněné jméno ani příjmení.".into()));
            }
            lives.insert(id, life_from_events(evs).0);
        }

        // rodiče a děti
        let mut partners: HashMap<i64, Vec<PersonId>> = HashMap::new();
        {
            let mut stmt = self
                .conn
                .prepare("SELECT id, partner1, partner2 FROM family")?;
            for row in stmt.query_map([], |r| {
                Ok((
                    r.get::<_, i64>(0)?,
                    r.get::<_, Option<PersonId>>(1)?,
                    r.get::<_, Option<PersonId>>(2)?,
                ))
            })? {
                let (f, a, b) = row?;
                partners.insert(f, [a, b].into_iter().flatten().collect());
            }
        }
        let mut parents_of: HashMap<PersonId, Vec<PersonId>> = HashMap::new();
        {
            let mut stmt = self
                .conn
                .prepare("SELECT family_id, person_id, relation FROM family_child")?;
            for row in stmt.query_map([], |r| {
                Ok((
                    r.get::<_, i64>(0)?,
                    r.get::<_, PersonId>(1)?,
                    r.get::<_, String>(2)?,
                ))
            })? {
                let (f, child, relation) = row?;
                for &p in partners.get(&f).into_iter().flatten() {
                    parents_of.entry(child).or_default().push(p);
                    // u adoptivních a nevlastních rodičů věk nerozhoduje
                    if relation != "birth" {
                        continue;
                    }
                    let (Some(pl), Some(cl)) = (lives.get(&p), lives.get(&child)) else {
                        continue;
                    };
                    let (sex, _) = people[&p];
                    let female = sex == crate::model::Sex::Female;
                    let role = match sex {
                        crate::model::Sex::Male => "Otec",
                        crate::model::Sex::Female => "Matka",
                        crate::model::Sex::Unknown => "Rodič",
                    };
                    let mut msgs = Vec::new();
                    parent_child(pl, cl, &format!("{role} {}", name_of(p)), female, &mut msgs);
                    issues.extend(msgs.into_iter().map(|m| (child, "parents", m)));
                }
            }
        }

        // svazky (sňatek, rozvod)
        {
            let mut stmt = self.conn.prepare(
                "SELECT family_id, kind, date_text FROM event WHERE family_id IS NOT NULL ORDER BY id",
            )?;
            let rows = stmt
                .query_map([], |r| {
                    Ok((
                        r.get::<_, i64>(0)?,
                        r.get::<_, String>(1)?,
                        r.get::<_, String>(2)?,
                    ))
                })?
                .collect::<Result<Vec<_>, _>>()?;
            for (f, kind, date) in rows {
                let ps = partners.get(&f).cloned().unwrap_or_default();
                let with = |me: PersonId| {
                    ps.iter()
                        .find(|&&p| p != me)
                        .map(|&p| format!("{} s {}", event_label(&kind), name_of(p)))
                        .unwrap_or_else(|| event_label(&kind).to_string())
                };
                if let Some(m) = check_date(&date) {
                    if let Some(&p) = ps.first() {
                        issues.push((p, "date", format!("{}: {m}", with(p))));
                    }
                    continue;
                }
                let s = text_span(&date);
                for &p in &ps {
                    let Some(life) = lives.get(&p) else { continue };
                    let msg = if surely_before(s, life.birth, 0) {
                        Some("osoba se v té době ještě nenarodila.")
                    } else if min_age > 0 && surely_before(s, life.birth, -min_age) {
                        Some("osobě by bylo méně, než je nejnižší věk v nastavení.")
                    } else if surely_before(life.death, s, 0) {
                        Some("osoba v té době už nežila.")
                    } else {
                        None
                    };
                    if let Some(m) = msg {
                        issues.push((p, "union", format!("{}: {m}", with(p))));
                    }
                }
            }
        }

        // možné duplicity: stejné jméno a stejné datum narození
        let mut same: HashMap<(String, String), Vec<PersonId>> = HashMap::new();
        for (&id, evs) in &events {
            let Some(birth) = evs
                .iter()
                .find(|e| e.kind == "birth" && !e.date.trim().is_empty())
            else {
                continue;
            };
            if let Some(n) = names.get(&id) {
                same.entry((crate::search::fold(n), birth.date.trim().to_string()))
                    .or_default()
                    .push(id);
            }
        }
        for ids in same.values().filter(|ids| ids.len() > 1) {
            for &id in ids {
                let others: Vec<String> = ids
                    .iter()
                    .filter(|&&o| o != id)
                    .map(|&o| name_of(o))
                    .collect();
                issues.push((
                    id,
                    "duplicate",
                    format!(
                        "Stejné jméno a datum narození má i jiná osoba ({}). Není zapsaná dvakrát?",
                        others.join(", ")
                    ),
                ));
            }
        }

        // osoba je sama sobě předkem
        for &id in people.keys() {
            let mut seen = HashSet::new();
            let mut queue: Vec<PersonId> = parents_of.get(&id).cloned().unwrap_or_default();
            while let Some(p) = queue.pop() {
                if p == id {
                    issues.push((
                        id,
                        "cycle",
                        "Osoba je sama sobě předkem. Některý rodič je připojený chybně.".into(),
                    ));
                    break;
                }
                if seen.insert(p) {
                    queue.extend(parents_of.get(&p).into_iter().flatten().copied());
                }
            }
        }

        let mut refs: HashMap<PersonId, Option<PersonRef>> = HashMap::new();
        let mut out = Vec::new();
        for (id, kind, message) in issues {
            let person = match refs.entry(id) {
                std::collections::hash_map::Entry::Occupied(e) => e.get().clone(),
                std::collections::hash_map::Entry::Vacant(e) => {
                    e.insert(self.person_ref(id)?).clone()
                }
            };
            if let Some(person) = person {
                out.push(TreeIssue {
                    person,
                    kind: kind.to_string(),
                    message,
                });
            }
        }
        out.sort_by_cached_key(|i| (crate::search::fold(&i.person.name), i.person.id));
        Ok(out)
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

#[cfg(test)]
mod limits_tests {
    //! Nastavitelné meze kontrol (s mezemi předanými přímo, aby se testy neovlivňovaly).
    use super::*;

    fn life(birth: &str, death: &str) -> Life {
        Life {
            birth: text_span(birth),
            death: text_span(death),
        }
    }

    fn person(birth: &str, death: &str) -> PersonData {
        PersonData {
            living: death.is_empty(),
            events: [("birth", birth), ("death", death)]
                .into_iter()
                .filter(|(_, d)| !d.is_empty())
                .map(|(k, d)| EventData {
                    kind: k.into(),
                    date: d.into(),
                    ..Default::default()
                })
                .collect(),
            ..Default::default()
        }
    }

    #[test]
    fn year_limits() {
        let l = CheckLimits {
            min_year: 1600,
            max_year: Some(1950),
            ..Default::default()
        };
        assert!(check_date_with("1550", &l).is_some());
        assert!(check_date_with("1550", &CheckLimits::default()).is_none());
        assert!(check_date_with("1960", &l).unwrap().contains("mezí"));
        assert!(check_date_with("1900", &l).is_none());
    }

    #[test]
    fn max_age() {
        let data = person("1800", "1905");
        assert!(own_checks_with(&data, &CheckLimits::default()).is_empty());
        let l = CheckLimits {
            max_age: 100,
            ..Default::default()
        };
        let w = own_checks_with(&data, &l);
        assert_eq!(w.len(), 1);
        assert!(w[0].message.contains("100 let"));
    }

    #[test]
    fn parent_ages_and_father_death() {
        let child = life("1900", "");
        let mut out = Vec::new();
        parent_child_with(
            &life("1886", ""),
            &child,
            "Otec",
            false,
            &CheckLimits::default(),
            &mut out,
        );
        assert!(out.is_empty());
        let strict = CheckLimits {
            min_parent_age: 15,
            ..Default::default()
        };
        parent_child_with(&life("1886", ""), &child, "Otec", false, &strict, &mut out);
        assert_eq!(out.len(), 1);
        assert!(out[0].contains("15 let"));

        out.clear();
        let mother = CheckLimits {
            max_mother_age: 40,
            ..Default::default()
        };
        parent_child_with(&life("1855", ""), &child, "Matka", true, &mother, &mut out);
        assert!(out[0].contains("40 let"));

        out.clear();
        let dead_father = life("1860", "1897");
        parent_child_with(
            &dead_father,
            &child,
            "Otec",
            false,
            &CheckLimits::default(),
            &mut out,
        );
        assert_eq!(out.len(), 1);
        out.clear();
        let off = CheckLimits {
            father_death: false,
            ..Default::default()
        };
        parent_child_with(&dead_father, &child, "Otec", false, &off, &mut out);
        assert!(out.is_empty());
    }
}

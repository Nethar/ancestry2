//! Textová shrnutí osoby a svatby (jako v Ancestry 1): údaje, délka života
//! a manželství, znamení zvěrokruhu, příbuzní, bydliště, vzdělání, povolání.

use crate::card::{CardEvent, PersonCard, PersonRef, Union};
use crate::date::{GenDate, PartialDate};
use crate::edit::now_iso;
use crate::model::{FamilyId, NameKind, PersonId, Sex};
use crate::store::{Store, StoreError};

/// Bod v čase z textu data: jednoduché datum (i přibližné), u rozmezí začátek.
fn point(text: &str) -> Option<PartialDate> {
    match GenDate::parse_legacy(text)? {
        GenDate::Single { date, .. } => Some(date),
        GenDate::Between { from, .. } => Some(from),
        GenDate::Period { from, .. } => from,
        GenDate::Text(_) => None,
    }
}

fn today() -> PartialDate {
    let s = now_iso();
    let n = |a: usize, b: usize| s.get(a..b).and_then(|x| x.parse::<i32>().ok());
    PartialDate {
        year: n(0, 4).unwrap_or(2000),
        month: n(5, 7).map(|m| m as u8),
        day: n(8, 10).map(|d| d as u8),
    }
}

fn plural(n: i64, one: &str, few: &str, many: &str) -> String {
    let w = match n {
        1 => one,
        2..=4 => few,
        _ => many,
    };
    format!("{n} {w}")
}

fn days_in_month(year: i32, month: u8) -> i64 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        _ if (year % 4 == 0 && year % 100 != 0) || year % 400 == 0 => 29,
        _ => 28,
    }
}

/// Doba mezi dvěma daty: „72 let, 3 měsíce a 5 dní“, při neúplných datech jen roky.
pub fn duration(from: PartialDate, to: PartialDate) -> Option<String> {
    if to.sort_key() < from.sort_key() {
        return None;
    }
    match (from.month, from.day, to.month, to.day) {
        (Some(m1), Some(d1), Some(m2), Some(d2)) => {
            let mut years = (to.year - from.year) as i64;
            let mut months = m2 as i64 - m1 as i64;
            let mut days = d2 as i64 - d1 as i64;
            if days < 0 {
                months -= 1;
                let (py, pm) = if m2 == 1 {
                    (to.year - 1, 12)
                } else {
                    (to.year, m2 - 1)
                };
                days += days_in_month(py, pm);
            }
            if months < 0 {
                years -= 1;
                months += 12;
            }
            let mut parts = vec![plural(years, "rok", "roky", "let")];
            if months > 0 {
                parts.push(plural(months, "měsíc", "měsíce", "měsíců"));
            }
            if days > 0 {
                parts.push(plural(days, "den", "dny", "dní"));
            }
            let last = parts.pop().unwrap_or_default();
            Some(if parts.is_empty() {
                last
            } else {
                format!("{} a {}", parts.join(", "), last)
            })
        }
        _ => {
            let years = (to.year - from.year) as i64;
            Some(format!("asi {}", plural(years, "rok", "roky", "let")))
        }
    }
}

/// Znamení zvěrokruhu podle dne a měsíce narození.
pub fn zodiac(month: u8, day: u8) -> &'static str {
    const SIGNS: [(u8, u8, &str); 12] = [
        (1, 20, "Kozoroh"),
        (2, 19, "Vodnář"),
        (3, 21, "Ryby"),
        (4, 21, "Beran"),
        (5, 22, "Býk"),
        (6, 22, "Blíženci"),
        (7, 23, "Rak"),
        (8, 23, "Lev"),
        (9, 23, "Panna"),
        (10, 24, "Váhy"),
        (11, 23, "Štír"),
        (12, 22, "Střelec"),
    ];
    let (m, until, sign) = SIGNS[(month.clamp(1, 12) - 1) as usize];
    if day < until {
        sign
    } else {
        SIGNS[(m % 12) as usize].2
    }
}

fn first<'a>(events: &'a [CardEvent], kind: &str) -> Option<&'a CardEvent> {
    events
        .iter()
        .filter(|e| e.kind == kind)
        .max_by_key(|e| e.primary)
}

fn detail(e: &CardEvent, kind: &str) -> Vec<String> {
    e.details
        .iter()
        .filter(|d| d.kind == kind && !d.value.trim().is_empty())
        .map(|d| d.value.trim().to_string())
        .collect()
}

fn with_life(p: &PersonRef) -> String {
    let year = |s: &Option<String>| s.as_deref().and_then(point).map(|d| d.year.to_string());
    match (year(&p.birth), year(&p.death)) {
        (None, None) => p.name.clone(),
        (Some(b), None) => format!("{} (* {b})", p.name),
        (None, Some(d)) => format!("{} († {d})", p.name),
        (Some(b), Some(d)) => format!("{} ({b}–{d})", p.name),
    }
}

fn date_place(e: &CardEvent) -> String {
    [e.date.trim(), e.place.trim()]
        .into_iter()
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join(", ")
}

/// Konec soužití: rozvod, úmrtí dřív zesnulého partnera, nebo dnešek.
fn union_end(u: &Union, me: &PersonRef) -> Option<PartialDate> {
    if let Some(d) = first(&u.events, "divorce").and_then(|e| point(&e.date)) {
        return Some(d);
    }
    if u.kind == "divorced" {
        return None;
    }
    let death = |p: &PersonRef| p.death.as_deref().and_then(point);
    let partner = u.partner.as_ref();
    let mine = if me.living { None } else { death(me) };
    let theirs = match partner {
        Some(p) if !p.living => death(p),
        _ => None,
    };
    let my_dead = !me.living;
    let their_dead = partner.is_some_and(|p| !p.living);
    match (my_dead, their_dead) {
        (false, false) => Some(today()),
        (true, true) => match (mine, theirs) {
            (Some(a), Some(b)) => Some(if a.sort_key() < b.sort_key() { a } else { b }),
            _ => None,
        },
        (true, false) => mine,
        (false, true) => theirs,
    }
}

fn union_lines(u: &Union, me: &PersonRef, out: &mut Vec<String>) {
    let name = u
        .partner
        .as_ref()
        .map(with_life)
        .unwrap_or_else(|| "neznámý partner".into());
    let wedding = first(&u.events, "marriage");
    let mut line = format!("   {name}");
    if let Some(w) = wedding.filter(|w| !w.date.trim().is_empty()) {
        line += &format!(" (sňatek {}", w.date.trim());
        if let Some(d) = first(&u.events, "divorce").filter(|d| !d.date.trim().is_empty()) {
            line += &format!(", rozvod {}", d.date.trim());
        }
        line += ")";
    }
    out.push(line);
    if let (Some(start), Some(end)) = (wedding.and_then(|w| point(&w.date)), union_end(u, me))
        && let Some(d) = duration(start, end)
    {
        let still =
            u.kind != "divorced" && me.living && u.partner.as_ref().is_some_and(|p| p.living);
        out.push(format!(
            "      délka manželství: {d}{}",
            if still { ", trvá dodnes" } else { "" }
        ));
    }
}

fn section(out: &mut Vec<String>, title: &str, lines: Vec<String>) {
    if lines.is_empty() {
        return;
    }
    out.push(format!("{title}:"));
    out.extend(lines.into_iter().map(|l| format!("   {l}")));
    out.push(String::new());
}

fn person_text(card: &PersonCard) -> String {
    let p = &card.person;
    let female = p.sex == Sex::Female;
    let a = if female { "a" } else { "" };
    let mut out = vec![p.name.clone()];
    for n in &card.names {
        let full = format!("{} {}", n.given, n.surname).trim().to_string();
        match n.kind {
            NameKind::Birth if !full.is_empty() => out.push(format!("rodné jméno: {full}")),
            NameKind::Nickname if !full.is_empty() => out.push(format!("přezdívka: {full}")),
            _ => {}
        }
    }
    out.push(String::new());

    let mut life = Vec::new();
    let birth = first(&card.events, "birth");
    if let Some(b) = birth.filter(|b| !date_place(b).is_empty()) {
        life.push(format!("narozen{a}: {}", date_place(b)));
        if let Some(PartialDate {
            month: Some(m),
            day: Some(d),
            ..
        }) = point(&b.date)
        {
            life.push(format!("znamení: {}", zodiac(m, d)));
        }
    }
    if let Some(b) = first(&card.events, "baptism").filter(|b| !date_place(b).is_empty()) {
        life.push(format!("pokřtěn{a}: {}", date_place(b)));
    }
    let death = first(&card.events, "death");
    if !p.living {
        if let Some(d) = death {
            let mut line = format!("zemřel{a}: {}", date_place(d));
            let cause = detail(d, "cause");
            if !cause.is_empty() {
                line += &format!(" ({})", cause.join(", "));
            }
            if !date_place(d).is_empty() || !cause.is_empty() {
                life.push(line);
            }
        }
        if let Some(b) = first(&card.events, "burial").filter(|b| !date_place(b).is_empty()) {
            life.push(format!("pohřben{a}: {}", date_place(b)));
        }
    }
    let start = birth.and_then(|b| point(&b.date));
    let end = if p.living {
        Some(today())
    } else {
        death.and_then(|d| point(&d.date))
    };
    if let (Some(s), Some(e)) = (start, end)
        && let Some(d) = duration(s, e)
    {
        life.push(format!(
            "{}: {d}",
            if p.living { "věk" } else { "délka života" }
        ));
    }
    if !life.is_empty() {
        out.extend(life);
        out.push(String::new());
    }

    if let Some(fam) = card.parents.first() {
        let mut lines = Vec::new();
        if let Some(f) = &fam.father {
            lines.push(format!("otec: {}", with_life(f)));
        }
        if let Some(m) = &fam.mother {
            lines.push(format!("matka: {}", with_life(m)));
        }
        if !lines.is_empty() {
            out.extend(lines);
            out.push(String::new());
        }
        section(
            &mut out,
            "sourozenci",
            fam.siblings.iter().map(with_life).collect(),
        );
        section(
            &mut out,
            "nevlastní sourozenci",
            fam.paternal_half_siblings
                .iter()
                .map(|s| format!("{} (po otci)", with_life(s)))
                .chain(
                    fam.maternal_half_siblings
                        .iter()
                        .map(|s| format!("{} (po matce)", with_life(s))),
                )
                .collect(),
        );
    }

    if !card.unions.is_empty() {
        out.push("partneři:".into());
        for u in &card.unions {
            union_lines(u, p, &mut out);
        }
        out.push(String::new());
    }
    section(
        &mut out,
        "děti",
        card.unions
            .iter()
            .flat_map(|u| u.children.iter())
            .map(with_life)
            .collect(),
    );

    for (kind, title) in [
        ("residence", "bydliště"),
        ("education", "vzdělání"),
        ("occupation", "povolání"),
    ] {
        let lines = card
            .events
            .iter()
            .filter(|e| e.kind == kind)
            .map(|e| {
                let what = [e.description.trim(), e.place.trim()]
                    .into_iter()
                    .filter(|s| !s.is_empty())
                    .collect::<Vec<_>>()
                    .join(", ");
                if e.date.trim().is_empty() {
                    what
                } else {
                    format!("{what} ({})", e.date.trim())
                }
            })
            .filter(|s| !s.is_empty())
            .collect();
        section(&mut out, title, lines);
    }

    let mut other = Vec::new();
    for at in &card.attributes {
        if !p.living && matches!(at.kind.as_str(), "email" | "phone" | "web") {
            continue;
        }
        let label = at.label.clone().unwrap_or_else(|| {
            match at.kind.as_str() {
                "religion" => "vyznání",
                "nationality" => "národnost",
                "citizenship" => "státní příslušnost",
                "email" => "e-mail",
                "phone" => "telefon",
                "web" => "web",
                k => k,
            }
            .to_string()
        });
        other.push(format!("{label}: {}", at.value));
    }
    if let Some(b) = first(&card.events, "baptism") {
        let godparents = detail(b, "godparent");
        if !godparents.is_empty() {
            other.push(format!("kmotři: {}", godparents.join(", ")));
        }
    }
    if !other.is_empty() {
        out.extend(other);
        out.push(String::new());
    }
    for (kind, title) in [("registry", "Informace o matrikách"), ("note", "Poznámky")] {
        let texts: Vec<&str> = card
            .notes
            .iter()
            .filter(|n| n.kind == kind && !n.text.trim().is_empty())
            .map(|n| n.text.trim())
            .collect();
        if !texts.is_empty() {
            out.push(format!("{title}:"));
            out.extend(texts.into_iter().map(String::from));
            out.push(String::new());
        }
    }
    while out.last().is_some_and(|l| l.is_empty()) {
        out.pop();
    }
    out.join("\n")
}

impl Store {
    /// Textové shrnutí osoby (k uložení nebo vytištění).
    pub fn person_summary_text(&self, id: PersonId) -> Result<Option<String>, StoreError> {
        Ok(self.person_card(id)?.map(|c| person_text(&c)))
    }

    /// Textové shrnutí svatby či svazku z pohledu osoby `person`.
    pub fn union_summary_text(
        &self,
        person: PersonId,
        family: FamilyId,
    ) -> Result<Option<String>, StoreError> {
        let Some(card) = self.person_card(person)? else {
            return Ok(None);
        };
        let Some(u) = card.unions.iter().find(|u| u.family_id == family) else {
            return Ok(None);
        };
        let me = &card.person;
        let partner = u.partner.as_ref();
        let mut out = vec![format!(
            "{} a {}",
            with_life(me),
            partner
                .map(with_life)
                .unwrap_or_else(|| "neznámý partner".into())
        )];
        out.push(String::new());
        out.push(
            match u.kind.as_str() {
                "married" => "manželé",
                "divorced" => "rozvedení",
                _ => "partneři (bez sňatku)",
            }
            .into(),
        );
        if let Some(w) = first(&u.events, "marriage") {
            if !date_place(w).is_empty() {
                out.push(format!("sňatek: {}", date_place(w)));
            }
            let officiant = detail(w, "officiant");
            if !officiant.is_empty() {
                out.push(format!("oddávající: {}", officiant.join(", ")));
            }
            let witnesses = detail(w, "witnesses");
            if !witnesses.is_empty() {
                out.push(format!("svědci: {}", witnesses.join(", ")));
            }
        }
        if let Some(d) = first(&u.events, "divorce").filter(|d| !date_place(d).is_empty()) {
            out.push(format!("rozvod: {}", date_place(d)));
        }
        if let (Some(start), Some(end)) = (
            first(&u.events, "marriage").and_then(|w| point(&w.date)),
            union_end(u, me),
        ) && let Some(d) = duration(start, end)
        {
            let still = u.kind != "divorced" && me.living && partner.is_some_and(|p| p.living);
            out.push(format!(
                "délka manželství: {d}{}",
                if still { ", trvá dodnes" } else { "" }
            ));
        }
        out.push(String::new());
        if u.children.is_empty() {
            out.push("společné děti: žádné".into());
        } else {
            out.push(format!("společné děti ({}):", u.children.len()));
            out.extend(u.children.iter().map(|c| format!("   {}", with_life(c))));
        }
        Ok(Some(out.join("\n")))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn durations_and_signs() {
        assert_eq!(
            duration(PartialDate::ymd(1900, 3, 15), PartialDate::ymd(1972, 6, 20)).unwrap(),
            "72 let, 3 měsíce a 5 dní"
        );
        assert_eq!(
            duration(PartialDate::ymd(2000, 1, 31), PartialDate::ymd(2001, 1, 31)).unwrap(),
            "1 rok"
        );
        assert_eq!(
            duration(PartialDate::year(1900), PartialDate::year(1950)).unwrap(),
            "asi 50 let"
        );
        assert!(duration(PartialDate::year(1950), PartialDate::year(1900)).is_none());
        assert_eq!(zodiac(3, 15), "Ryby");
        assert_eq!(zodiac(3, 21), "Beran");
        assert_eq!(zodiac(12, 25), "Kozoroh");
        assert_eq!(zodiac(1, 19), "Kozoroh");
        assert_eq!(zodiac(1, 20), "Vodnář");
    }
}

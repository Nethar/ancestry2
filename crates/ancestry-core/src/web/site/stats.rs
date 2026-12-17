//! Statistika rodokmenu pro web (jen z údajů, které smějí na web).

use std::collections::{HashMap, HashSet};
use std::fmt::Write;

use crate::date::PartialDate;
use crate::model::{PersonId, Sex};

use super::html::{h, person_link};
use super::model::{Model, Person, exact, point};

/// Věk v celých letech mezi dvěma daty (bez měsíců se počítá jen z roků).
pub(crate) fn age(from: PartialDate, to: PartialDate) -> Option<i32> {
    let mut y = to.year - from.year;
    if let (Some(fm), Some(tm)) = (from.month, to.month)
        && (tm, to.day.unwrap_or(31)) < (fm, from.day.unwrap_or(1))
    {
        y -= 1;
    }
    (y >= 0).then_some(y)
}

/// Den v týdnu (0 = pondělí) podle gregoriánského kalendáře.
pub(crate) fn weekday(y: i32, m: u8, d: u8) -> usize {
    // počet dní od 1. 1. 1970 (algoritmus „days from civil“)
    let y = if m <= 2 { y - 1 } else { y } as i64;
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let m = m as i64;
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d as i64 - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let days = era * 146_097 + doe - 719_468;
    // 1. 1. 1970 byl čtvrtek
    (days + 3).rem_euclid(7) as usize
}

const MONTHS: [&str; 12] = [
    "leden",
    "únor",
    "březen",
    "duben",
    "květen",
    "červen",
    "červenec",
    "srpen",
    "září",
    "říjen",
    "listopad",
    "prosinec",
];
const DAYS: [&str; 7] = [
    "pondělí",
    "úterý",
    "středa",
    "čtvrtek",
    "pátek",
    "sobota",
    "neděle",
];

fn years_text(n: i32) -> String {
    match n {
        1 => "1 rok".into(),
        2..=4 => format!("{n} roky"),
        _ => format!("{n} let"),
    }
}

fn birth(p: &Person) -> Option<PartialDate> {
    p.card.person.birth.as_deref().and_then(point)
}

fn death(p: &Person) -> Option<PartialDate> {
    p.card.person.death.as_deref().and_then(point)
}

/// Nejdelší řada rodič → dítě mezi osobami na webu.
fn generations(m: &Model) -> usize {
    fn depth(
        m: &Model,
        id: PersonId,
        memo: &mut HashMap<PersonId, usize>,
        stack: &mut HashSet<PersonId>,
    ) -> usize {
        if let Some(&d) = memo.get(&id) {
            return d;
        }
        if !stack.insert(id) {
            return 0; // zacyklená data
        }
        let mut best = 0;
        if let Some(p) = m.person(id) {
            for u in &p.card.unions {
                for c in &u.children {
                    best = best.max(depth(m, c.id, memo, stack));
                }
            }
        }
        stack.remove(&id);
        memo.insert(id, best + 1);
        best + 1
    }
    let mut memo = HashMap::new();
    let mut stack = HashSet::new();
    m.people
        .iter()
        .map(|p| depth(m, p.id(), &mut memo, &mut stack))
        .max()
        .unwrap_or(0)
}

fn top_names<'a>(names: impl Iterator<Item = &'a str>, n: usize) -> Vec<(String, usize)> {
    let mut count: HashMap<String, usize> = HashMap::new();
    for name in names {
        let name = name.trim();
        if !name.is_empty() {
            *count.entry(name.to_string()).or_default() += 1;
        }
    }
    let mut v: Vec<_> = count.into_iter().filter(|(_, c)| *c > 1).collect();
    v.sort_by(|a, b| {
        b.1.cmp(&a.1)
            .then_with(|| super::super::data::cmp_cs(&a.0, &b.0))
    });
    v.truncate(n);
    v
}

fn bars(title: &str, labels: &[&str], counts: &[usize]) -> String {
    let max = counts.iter().copied().max().unwrap_or(0).max(1);
    let total: usize = counts.iter().sum();
    if total == 0 {
        return String::new();
    }
    let mut s = format!(
        r#"<section class="card"><h2>{}</h2><div class="bars">"#,
        h(title)
    );
    for (l, &c) in labels.iter().zip(counts) {
        let _ = write!(
            s,
            r#"<div class="bar"><span class="label">{}</span><span class="track"><span class="fill" style="width:{}%"></span></span><span class="count">{c}</span></div>"#,
            h(l),
            c * 100 / max
        );
    }
    s.push_str("</div></section>");
    s
}

struct Extreme<'a> {
    value: i32,
    person: &'a Person,
}

fn record<'a>(best: &mut Option<Extreme<'a>>, value: i32, person: &'a Person, max: bool) {
    let better = match best {
        None => true,
        Some(b) => (max && value > b.value) || (!max && value < b.value),
    };
    if better {
        *best = Some(Extreme { value, person });
    }
}

fn avg(v: &[i32]) -> Option<String> {
    (!v.is_empty()).then(|| {
        let a = v.iter().map(|&x| x as f64).sum::<f64>() / v.len() as f64;
        format!("{:.1} let", a).replace('.', ",")
    })
}

/// Obsah stránky statistiky.
pub(crate) fn render(m: &Model) -> String {
    let mut s = String::from(r#"<h1>Statistika rodokmenu</h1><div class="grid">"#);
    let count = |f: &dyn Fn(&Person) -> bool| m.people.iter().filter(|p| f(p)).count();
    let men = count(&|p| p.summary.sex == Sex::Male);
    let women = count(&|p| p.summary.sex == Sex::Female);
    let living = count(&|p| p.living);
    let _ = write!(
        s,
        r#"<section class="card"><h2>Osoby</h2><dl class="facts">
<dt>Celkem</dt><dd>{} ({living} naživu)</dd>
<dt>Muži</dt><dd>{men} ({} naživu)</dd>
<dt>Ženy</dt><dd>{women} ({} naživu)</dd>
<dt>Generací</dt><dd>{}</dd>
<dt>Svazků</dt><dd>{}</dd>
</dl></section>"#,
        m.people.len(),
        count(&|p| p.living && p.summary.sex == Sex::Male),
        count(&|p| p.living && p.summary.sex == Sex::Female),
        generations(m),
        m.families.len(),
    );

    // věk a délka života
    for (sex, title) in [(Sex::Male, "Muži"), (Sex::Female, "Ženy")] {
        let mut oldest_dead = None;
        let mut youngest_dead = None;
        let mut oldest_living = None;
        let mut lifespans = Vec::new();
        let mut first_marriage = Vec::new();
        let mut first_child = Vec::new();
        let mut most_children: Option<Extreme> = None;
        for p in m.people.iter().filter(|p| p.summary.sex == sex) {
            let b = birth(p);
            if let Some(b) = b {
                if let Some(d) = death(p) {
                    if let Some(a) = age(b, d) {
                        lifespans.push(a);
                        record(&mut oldest_dead, a, p, true);
                        record(&mut youngest_dead, a, p, false);
                    }
                } else if p.living
                    && let Some(a) = age(b, m.today)
                {
                    record(&mut oldest_living, a, p, true);
                }
                let marriages = p
                    .card
                    .unions
                    .iter()
                    .flat_map(|u| u.events.iter())
                    .filter(|e| e.kind == "marriage")
                    .filter_map(|e| point(&e.date))
                    .min();
                if let Some(a) = marriages.and_then(|d| age(b, d)) {
                    first_marriage.push(a);
                }
                let child = p
                    .card
                    .unions
                    .iter()
                    .flat_map(|u| u.children.iter())
                    .filter_map(|c| c.birth.as_deref().and_then(point))
                    .min();
                if let Some(a) = child.and_then(|d| age(b, d)) {
                    first_child.push(a);
                }
            }
            let n: usize = p.card.unions.iter().map(|u| u.children.len()).sum();
            if n > 0 {
                record(&mut most_children, n as i32, p, true);
            }
        }
        let mut rows = String::new();
        let mut row = |label: &str, value: String| {
            let _ = write!(rows, "<dt>{}</dt><dd>{value}</dd>", h(label));
        };
        let who =
            |e: &Extreme, text: String| format!("{text} – {}", person_link(&e.person.card.person));
        if let Some(e) = &oldest_dead {
            row("Nejvyšší věk", who(e, years_text(e.value)));
        }
        if let Some(e) = youngest_dead.as_ref().filter(|y| {
            oldest_dead
                .as_ref()
                .is_some_and(|o| o.person.id() != y.person.id())
        }) {
            row("Nejnižší věk zesnulých", who(e, years_text(e.value)));
        }
        if let Some(e) = &oldest_living {
            row("Nejstarší žijící", who(e, years_text(e.value)));
        }
        if let Some(a) = avg(&lifespans) {
            row("Průměrná délka života", a);
        }
        if let Some(a) = avg(&first_marriage) {
            row("Průměrný věk při 1. sňatku", a);
        }
        if let Some(a) = avg(&first_child) {
            row("Průměrný věk při 1. dítěti", a);
        }
        if let Some(e) = &most_children {
            row("Nejvíce dětí", who(e, e.value.to_string()));
        }
        let names = top_names(
            m.people
                .iter()
                .filter(|p| p.summary.sex == sex)
                .map(|p| p.summary.given.as_str()),
            5,
        );
        if !names.is_empty() {
            row(
                "Nejčastější jména",
                names
                    .iter()
                    .map(|(n, c)| format!("{} ({c}×)", h(n)))
                    .collect::<Vec<_>>()
                    .join(", "),
            );
        }
        if !rows.is_empty() {
            let _ = write!(
                s,
                r#"<section class="card"><h2>{title}</h2><dl class="facts">{rows}</dl></section>"#
            );
        }
    }

    let surnames = top_names(m.people.iter().map(|p| p.surname()), 10);
    if !surnames.is_empty() {
        s.push_str(r#"<section class="card"><h2>Nejčastější příjmení</h2><ol class="names">"#);
        for (n, c) in surnames {
            let _ = write!(s, "<li>{} <span class=\"years\">{c}×</span></li>", h(&n));
        }
        s.push_str("</ol></section>");
    }

    // měsíce a dny v týdnu
    let mut by_month = [[0usize; 12]; 3];
    let mut by_day = [[0usize; 7]; 3];
    let mut add = |kind: usize, text: &str| {
        if let Some(d) = point(text)
            && let Some(mo) = d.month
            && (1..=12).contains(&mo)
        {
            by_month[kind][mo as usize - 1] += 1;
        }
        if let Some(d) = exact(text) {
            by_day[kind][weekday(d.year, d.month.unwrap_or(1), d.day.unwrap_or(1))] += 1;
        }
    };
    for p in &m.people {
        if let Some(b) = &p.card.person.birth {
            add(0, b);
        }
        if let Some(d) = &p.card.person.death {
            add(1, d);
        }
    }
    for f in m.families.values() {
        for e in f.events.iter().filter(|e| e.kind == "marriage") {
            add(2, &e.date);
        }
    }
    for (i, what) in ["Narození", "Úmrtí", "Sňatky"].iter().enumerate() {
        s.push_str(&bars(
            &format!("{what} podle měsíců"),
            &MONTHS,
            &by_month[i],
        ));
        s.push_str(&bars(
            &format!("{what} podle dnů v týdnu"),
            &DAYS,
            &by_day[i],
        ));
    }
    s.push_str("</div>");
    s.push_str(r#"<p class="note">Údaje bez přesného data jsou přibližné. Statistika počítá jen s údaji zveřejněnými na tomto webu.</p>"#);
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ages_and_weekdays() {
        assert_eq!(
            age(PartialDate::ymd(1900, 5, 10), PartialDate::ymd(1950, 5, 9)),
            Some(49)
        );
        assert_eq!(
            age(PartialDate::ymd(1900, 5, 10), PartialDate::ymd(1950, 5, 10)),
            Some(50)
        );
        assert_eq!(age(PartialDate::year(1900), PartialDate::year(1899)), None);
        // 17. 12. 2026 je čtvrtek, 1. 1. 1900 pondělí, 29. 2. 2000 úterý
        assert_eq!(weekday(2026, 12, 17), 3);
        assert_eq!(weekday(1900, 1, 1), 0);
        assert_eq!(weekday(2000, 2, 29), 1);
    }
}

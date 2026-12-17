//! Počítání s kalendářními daty: den v týdnu, rozdíl dvou dat, přičtení doby.
//! Používá gregoriánský kalendář i pro data před jeho zavedením (v Čechách 1584).

use serde::{Deserialize, Serialize};

use crate::date::{DateQualifier, GenDate, PartialDate};

/// Úplné datum (den, měsíc, rok).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct Ymd {
    pub year: i32,
    pub month: u8,
    pub day: u8,
}

pub const MONTHS: [&str; 12] = [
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

/// Měsíc ve 2. pádě („5. ledna“).
pub const MONTHS_GENITIVE: [&str; 12] = [
    "ledna",
    "února",
    "března",
    "dubna",
    "května",
    "června",
    "července",
    "srpna",
    "září",
    "října",
    "listopadu",
    "prosince",
];

/// Měsíc v 6. pádě („v lednu“).
pub const MONTHS_LOCATIVE: [&str; 12] = [
    "v lednu",
    "v únoru",
    "v březnu",
    "v dubnu",
    "v květnu",
    "v červnu",
    "v červenci",
    "v srpnu",
    "v září",
    "v říjnu",
    "v listopadu",
    "v prosinci",
];

/// Dny v týdnu od pondělí.
pub const WEEKDAYS: [&str; 7] = [
    "pondělí",
    "úterý",
    "středa",
    "čtvrtek",
    "pátek",
    "sobota",
    "neděle",
];

/// Dny v týdnu v 6. pádě („v pondělí“).
pub const WEEKDAYS_LOCATIVE: [&str; 7] = [
    "v pondělí",
    "v úterý",
    "ve středu",
    "ve čtvrtek",
    "v pátek",
    "v sobotu",
    "v neděli",
];

pub fn is_leap(year: i32) -> bool {
    (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
}

pub fn days_in_month(year: i32, month: u8) -> u8 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        _ if is_leap(year) => 29,
        _ => 28,
    }
}

impl Ymd {
    pub fn new(year: i32, month: u8, day: u8) -> Option<Self> {
        ((1..=12).contains(&month) && day >= 1 && day <= days_in_month(year, month))
            .then_some(Self { year, month, day })
    }

    /// Počet dní od 1. 1. 1970 (algoritmus H. Hinnanta, funguje i pro dávná data).
    pub fn to_days(self) -> i64 {
        let y = self.year as i64 - i64::from(self.month <= 2);
        let era = y.div_euclid(400);
        let yoe = y - era * 400;
        let m = self.month as i64;
        let doy = (153 * (m + if m > 2 { -3 } else { 9 }) + 2) / 5 + self.day as i64 - 1;
        let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
        era * 146_097 + doe - 719_468
    }

    pub fn from_days(days: i64) -> Self {
        let z = days + 719_468;
        let era = z.div_euclid(146_097);
        let doe = z - era * 146_097;
        let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
        let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
        let mp = (5 * doy + 2) / 153;
        let day = (doy - (153 * mp + 2) / 5 + 1) as u8;
        let month = if mp < 10 { mp + 3 } else { mp - 9 } as u8;
        let year = (yoe + era * 400 + i64::from(month <= 2)) as i32;
        Self { year, month, day }
    }

    /// Den v týdnu: 0 = pondělí … 6 = neděle.
    pub fn weekday(self) -> usize {
        // 1. 1. 1970 byl čtvrtek
        (self.to_days() + 3).rem_euclid(7) as usize
    }

    pub fn add_days(self, days: i64) -> Self {
        Self::from_days(self.to_days() + days)
    }

    /// Přičte (nebo při záporných hodnotách odečte) roky a měsíce; den se zkrátí
    /// na konec měsíce (31. 1. + 1 měsíc = 28. nebo 29. 2.).
    pub fn add_months(self, months: i64) -> Option<Self> {
        let total = self.year as i64 * 12 + (self.month as i64 - 1) + months;
        let year = i32::try_from(total.div_euclid(12)).ok()?;
        let month = (total.rem_euclid(12) + 1) as u8;
        Some(Self {
            year,
            month,
            day: self.day.min(days_in_month(year, month)),
        })
    }

    pub fn partial(self) -> PartialDate {
        PartialDate::ymd(self.year, self.month, self.day)
    }

    /// Zápis „5. 3. 1950“.
    pub fn format(self) -> String {
        format!("{}. {}. {}", self.day, self.month, self.year)
    }

    /// Zápis „5. března 1950“.
    pub fn format_long(self) -> String {
        format!(
            "{}. {} {}",
            self.day,
            MONTHS_GENITIVE[self.month as usize - 1],
            self.year
        )
    }

    /// Převede text na úplné datum: „5.3.1950“, „5. 3. 1950“ nebo „1950-03-05“.
    pub fn parse(text: &str) -> Option<Self> {
        let t = text.trim();
        if let [y, m, d] = t.split('-').collect::<Vec<_>>()[..]
            && y.len() == 4
        {
            return Self::new(y.parse().ok()?, m.parse().ok()?, d.parse().ok()?);
        }
        match GenDate::parse_legacy(t)? {
            GenDate::Single {
                date:
                    PartialDate {
                        year,
                        month: Some(m),
                        day: Some(d),
                    },
                qualifier: DateQualifier::Exact,
            } => Self::new(year, m, d),
            _ => None,
        }
    }
}

/// Doba mezi dvěma daty.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DateDifference {
    /// Celkový počet dní (kladný, i když je druhé datum dřívější).
    pub days: i64,
    pub years: i64,
    pub months: i64,
    /// Dny navíc po celých letech a měsících.
    pub rest_days: i64,
    pub weeks: i64,
    pub week_days: i64,
    /// Druhé datum je dřív než první.
    pub negative: bool,
    /// Slovně, např. „72 let, 3 měsíce a 5 dní“.
    pub text: String,
}

/// Rozdíl dvou dat po letech, měsících a dnech (jako v kalendáři: od 31. 1. do 1. 3. je 1 měsíc a 1 den).
pub fn difference(a: Ymd, b: Ymd) -> DateDifference {
    let negative = b < a;
    let (from, to) = if negative { (b, a) } else { (a, b) };
    let days = to.to_days() - from.to_days();
    // nejvíce celých měsíců, které se ještě vejdou
    let mut months = (to.year as i64 - from.year as i64) * 12 + to.month as i64 - from.month as i64;
    while months > 0 && from.add_months(months).is_some_and(|d| d > to) {
        months -= 1;
    }
    let anchor = from.add_months(months).unwrap_or(from);
    let rest_days = to.to_days() - anchor.to_days();
    let text = span_text(months / 12, months % 12, rest_days);
    DateDifference {
        days,
        years: months / 12,
        months: months % 12,
        rest_days,
        weeks: days / 7,
        week_days: days % 7,
        negative,
        text,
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

/// „1 rok, 3 měsíce a 5 dní“ (nulové části se vynechají).
pub fn span_text(years: i64, months: i64, days: i64) -> String {
    let mut parts = Vec::new();
    if years > 0 {
        parts.push(plural(years, "rok", "roky", "let"));
    }
    if months > 0 {
        parts.push(plural(months, "měsíc", "měsíce", "měsíců"));
    }
    if days > 0 || parts.is_empty() {
        parts.push(plural(days, "den", "dny", "dní"));
    }
    let last = parts.pop().unwrap_or_default();
    if parts.is_empty() {
        last
    } else {
        format!("{} a {last}", parts.join(", "))
    }
}

/// Přičte k datu roky, měsíce a dny (záporné hodnoty odečítají).
pub fn add_span(date: Ymd, years: i64, months: i64, days: i64) -> Option<Ymd> {
    let shifted = date.add_months(years.checked_mul(12)?.checked_add(months)?)?;
    let result = shifted.to_days().checked_add(days)?;
    // rozumný rozsah let, aby výsledek šel zobrazit
    (-1_000_000..=1_000_000)
        .contains(&(result / 365))
        .then(|| Ymd::from_days(result))
}

/// Výsledek kalkulačky dat pro uživatelské rozhraní.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DateInfo {
    pub date: Ymd,
    /// „5. 3. 1950“
    pub text: String,
    /// „5. března 1950“
    pub long: String,
    pub weekday: String,
    /// Znamení zvěrokruhu.
    pub zodiac: String,
    /// Pořadí dne v roce (1. leden = 1).
    pub day_of_year: i64,
    pub leap_year: bool,
    /// Datum je před zavedením gregoriánského kalendáře v Čechách (1584).
    pub before_gregorian: bool,
}

impl DateInfo {
    pub fn of(date: Ymd) -> Self {
        let jan1 = Ymd {
            year: date.year,
            month: 1,
            day: 1,
        };
        Self {
            date,
            text: date.format(),
            long: date.format_long(),
            weekday: WEEKDAYS[date.weekday()].to_string(),
            zodiac: crate::summary::zodiac(date.month, date.day).to_string(),
            day_of_year: date.to_days() - jan1.to_days() + 1,
            leap_year: is_leap(date.year),
            before_gregorian: date < Ymd::new(1584, 1, 17).expect("platné datum"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(y: i32, m: u8, day: u8) -> Ymd {
        Ymd::new(y, m, day).unwrap()
    }

    #[test]
    fn days_roundtrip_and_weekdays() {
        for days in [-800_000, -1, 0, 1, 19_000, 400_000] {
            assert_eq!(Ymd::from_days(days).to_days(), days);
        }
        assert_eq!(d(1970, 1, 1).to_days(), 0);
        assert_eq!(WEEKDAYS[d(2026, 12, 17).weekday()], "čtvrtek");
        assert_eq!(WEEKDAYS[d(1918, 10, 28).weekday()], "pondělí");
        assert_eq!(WEEKDAYS[d(1600, 2, 29).weekday()], "úterý");
    }

    #[test]
    fn differences() {
        let r = difference(d(1950, 3, 5), d(2026, 12, 17));
        assert_eq!((r.years, r.months, r.rest_days), (76, 9, 12));
        assert!(!r.negative);
        let r = difference(d(2024, 1, 31), d(2024, 3, 1));
        assert_eq!((r.years, r.months, r.rest_days, r.days), (0, 1, 1, 30));
        assert_eq!(r.text, "1 měsíc a 1 den");
        assert_eq!(difference(d(2000, 1, 1), d(2000, 1, 1)).text, "0 dní");
        assert_eq!(span_text(76, 9, 12), "76 let, 9 měsíců a 12 dní");
        let r = difference(d(2000, 1, 10), d(1999, 1, 10));
        assert!(r.negative);
        assert_eq!((r.years, r.days), (1, 365));
    }

    #[test]
    fn adding_spans() {
        assert_eq!(add_span(d(2024, 1, 31), 0, 1, 0), Some(d(2024, 2, 29)));
        assert_eq!(add_span(d(2024, 2, 29), 1, 0, 0), Some(d(2025, 2, 28)));
        assert_eq!(add_span(d(2026, 12, 17), 0, 0, 15), Some(d(2027, 1, 1)));
        assert_eq!(add_span(d(2026, 12, 17), -76, -9, -12), Some(d(1950, 3, 5)));
    }

    #[test]
    fn parses_dates() {
        assert_eq!(Ymd::parse("5.3.1950"), Some(d(1950, 3, 5)));
        assert_eq!(Ymd::parse(" 5. 3. 1950 "), Some(d(1950, 3, 5)));
        assert_eq!(Ymd::parse("1950-03-05"), Some(d(1950, 3, 5)));
        assert_eq!(Ymd::parse("31.2.1950"), None);
        assert_eq!(Ymd::parse("1950"), None);
        assert_eq!(Ymd::parse("okolo 5.3.1950"), None);
        assert_eq!(DateInfo::of(d(1950, 3, 5)).zodiac, "Ryby");
    }
}

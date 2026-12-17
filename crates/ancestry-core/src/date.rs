//! Genealogické datum: může být neúplné (jen rok), přibližné nebo rozmezí.
//! Pokrývá varianty ze staré verze (před, po, okolo, mezi, odhad, vypočteno,
//! text) a odpovídá datům v GEDCOM 7.

use serde::{Deserialize, Serialize};

/// Jednoduché datum, ve kterém může chybět den nebo měsíc.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct PartialDate {
    pub year: i32,
    pub month: Option<u8>,
    pub day: Option<u8>,
}

impl PartialDate {
    pub fn year(year: i32) -> Self {
        Self {
            year,
            month: None,
            day: None,
        }
    }

    pub fn ymd(year: i32, month: u8, day: u8) -> Self {
        Self {
            year,
            month: Some(month),
            day: Some(day),
        }
    }

    /// Hodnota pro řazení: chybějící měsíc/den se bere jako začátek.
    pub fn sort_key(&self) -> i64 {
        self.year as i64 * 10_000
            + self.month.unwrap_or(0) as i64 * 100
            + self.day.unwrap_or(0) as i64
    }
}

/// Upřesnění data.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum DateQualifier {
    Exact,
    About,
    Estimated,
    Calculated,
    Before,
    After,
}

/// Datum události.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum GenDate {
    /// Jedno datum s upřesněním.
    Single {
        date: PartialDate,
        qualifier: DateQualifier,
    },
    /// Mezi dvěma daty (GEDCOM `BET … AND …`).
    Between { from: PartialDate, to: PartialDate },
    /// Období od–do (GEDCOM `FROM … TO …`), např. bydliště.
    Period {
        from: Option<PartialDate>,
        to: Option<PartialDate>,
    },
    /// Volný text, který nejde rozumně převést.
    Text(String),
}

impl GenDate {
    pub fn exact(date: PartialDate) -> Self {
        GenDate::Single {
            date,
            qualifier: DateQualifier::Exact,
        }
    }

    /// Klíč pro chronologické řazení (`None` u čistého textu).
    pub fn sort_key(&self) -> Option<i64> {
        match self {
            GenDate::Single { date, .. } => Some(date.sort_key()),
            GenDate::Between { from, .. } => Some(from.sort_key()),
            GenDate::Period { from, to } => from.or(*to).map(|d| d.sort_key()),
            GenDate::Text(_) => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn partial_dates_sort_chronologically() {
        let a = GenDate::exact(PartialDate::year(1890));
        let b = GenDate::exact(PartialDate::ymd(1890, 3, 12));
        let c = GenDate::Between {
            from: PartialDate::year(1891),
            to: PartialDate::year(1893),
        };
        assert!(a.sort_key() < b.sort_key());
        assert!(b.sort_key() < c.sort_key());
        assert_eq!(GenDate::Text("za Rakouska".into()).sort_key(), None);
    }
}

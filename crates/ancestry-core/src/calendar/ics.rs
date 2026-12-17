//! Kalendář výročí ve formátu iCalendar (.ics, RFC 5545) pro Google, Apple
//! či Outlook kalendář: každé výročí je celodenní událost opakovaná každý rok.

use serde::{Deserialize, Serialize};

use crate::store::{Store, StoreError};

use super::anniversaries::{AnniversaryFilter, AnniversaryKind, occasions};
use super::gregorian::{Ymd, is_leap};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct IcsOptions {
    pub filter: AnniversaryFilter,
    /// Rok, od kterého se výročí v kalendáři opakují.
    pub from_year: i32,
    /// Upozornění tolik dní předem (žádné, je-li `None`).
    pub remind_days: Option<u32>,
    /// Název kalendáře.
    pub name: String,
}

impl Default for IcsOptions {
    fn default() -> Self {
        Self {
            filter: AnniversaryFilter::default(),
            from_year: 2000,
            remind_days: None,
            name: tr!("ics.calendar_name"),
        }
    }
}

/// Text podle RFC 5545 (čárky, středníky a zpětná lomítka se escapují).
fn escape(s: &str) -> String {
    s.replace('\\', "\\\\")
        .replace(';', "\\;")
        .replace(',', "\\,")
        .replace('\n', "\\n")
        .replace('\r', "")
}

/// Zalomí řádek po nejvýše 75 bajtech (pokračování začíná mezerou), nerozdělí znak UTF-8.
fn fold_line(line: &str, out: &mut String) {
    let mut len = 0;
    for c in line.chars() {
        if len + c.len_utf8() > 75 {
            out.push_str("\r\n ");
            len = 1;
        }
        out.push(c);
        len += c.len_utf8();
    }
    out.push_str("\r\n");
}

impl Store {
    /// Vytvoří kalendář výročí (.ics). `stamp` je čas vytvoření ve tvaru `20261217T120000Z`.
    pub fn anniversaries_ics(
        &self,
        options: &IcsOptions,
        stamp: &str,
    ) -> Result<String, StoreError> {
        let data = self.calendar_data()?;
        let tree_name = self.meta("name")?.unwrap_or_default();
        let mut lines: Vec<String> = vec![
            "BEGIN:VCALENDAR".into(),
            "VERSION:2.0".into(),
            "PRODID:-//Ancestry 2//Vyroci//CS".into(),
            "CALSCALE:GREGORIAN".into(),
            "METHOD:PUBLISH".into(),
            format!("X-WR-CALNAME:{}", escape(&options.name)),
        ];
        for o in occasions(&data, &options.filter) {
            let Some(day) = o.day else { continue };
            let names = o
                .persons
                .iter()
                .map(|p| p.name.as_str())
                .collect::<Vec<_>>()
                .join(&tr!("ics.and"));
            let (what, detail) = match o.kind {
                AnniversaryKind::Birth if o.living => {
                    (tr!("ics.birthday"), tr!("ics.born", year = o.year))
                }
                AnniversaryKind::Birth => (tr!("ics.birth"), o.life.clone()),
                AnniversaryKind::Death => (tr!("ics.death"), o.life.clone()),
                AnniversaryKind::Wedding => {
                    (tr!("ics.wedding"), tr!("ics.wedding_year", year = o.year))
                }
            };
            let summary = if detail.is_empty() {
                format!("{what}: {names}")
            } else {
                format!("{what}: {names} ({detail})")
            };
            let mut description = tr!("ics.date", date = o.date);
            if o.approximate {
                description.push_str(&tr!("ics.approximate"));
            }
            if !tree_name.is_empty() {
                description.push('\n');
                description.push_str(&tr!("ics.tree", name = tree_name));
            }
            // 29. 2. se slaví poslední den února
            let (start, rule) = if o.month == 2 && day == 29 {
                let d = if is_leap(options.from_year) { 29 } else { 28 };
                (
                    Ymd {
                        year: options.from_year,
                        month: 2,
                        day: d,
                    },
                    "RRULE:FREQ=YEARLY;BYMONTH=2;BYMONTHDAY=-1".to_string(),
                )
            } else {
                (
                    Ymd {
                        year: options.from_year,
                        month: o.month,
                        day,
                    },
                    "RRULE:FREQ=YEARLY".to_string(),
                )
            };
            let end = start.add_days(1);
            lines.push("BEGIN:VEVENT".into());
            lines.push(format!("UID:{}-{}@ancestry2", o.key, o.year));
            lines.push(format!("DTSTAMP:{stamp}"));
            lines.push(format!(
                "DTSTART;VALUE=DATE:{:04}{:02}{:02}",
                start.year, start.month, start.day
            ));
            lines.push(format!(
                "DTEND;VALUE=DATE:{:04}{:02}{:02}",
                end.year, end.month, end.day
            ));
            lines.push(rule);
            lines.push(format!("SUMMARY:{}", escape(&summary)));
            lines.push(format!("DESCRIPTION:{}", escape(&description)));
            lines.push("TRANSP:TRANSPARENT".into());
            lines.push(format!(
                "CATEGORIES:{}",
                match o.kind {
                    AnniversaryKind::Birth => tr!("ics.category_birthdays"),
                    AnniversaryKind::Death => tr!("ics.category_deaths"),
                    AnniversaryKind::Wedding => tr!("ics.category_weddings"),
                }
            ));
            if let Some(days) = options.remind_days {
                lines.push("BEGIN:VALARM".into());
                lines.push("ACTION:DISPLAY".into());
                lines.push(format!("DESCRIPTION:{}", escape(&summary)));
                lines.push(format!("TRIGGER:-P{days}D"));
                lines.push("END:VALARM".into());
            }
            lines.push("END:VEVENT".into());
        }
        lines.push("END:VCALENDAR".into());
        let mut out = String::new();
        for l in &lines {
            fold_line(l, &mut out);
        }
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn folds_long_lines_on_char_boundaries() {
        let mut out = String::new();
        fold_line(&format!("SUMMARY:{}", "ř".repeat(60)), &mut out);
        for line in out.split("\r\n") {
            assert!(line.len() <= 75);
        }
        assert_eq!(
            out.replace("\r\n ", ""),
            format!("SUMMARY:{}\r\n", "ř".repeat(60))
        );
        assert_eq!(escape("a,b;c\\d\ne"), "a\\,b\\;c\\\\d\\ne");
    }
}

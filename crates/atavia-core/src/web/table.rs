//! Export osob do tabulky (CSV, XLSX) s volbou sloupců.
//! Nahrazuje „Export TXT pro Excel“ z Ancestry 1.

use serde::{Deserialize, Serialize};

use crate::card::{CardEvent, PersonCard};
use crate::model::{NameKind, Sex};
use crate::store::{Store, StoreError};

use super::data::{Dataset, Entry, Selection};

/// Sloupec tabulky.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Column {
    Ident,
    Given,
    Surname,
    BirthSurname,
    TitleBefore,
    TitleAfter,
    Sex,
    Living,
    BirthDate,
    BirthPlace,
    BaptismDate,
    BaptismPlace,
    DeathDate,
    DeathPlace,
    DeathCause,
    BurialDate,
    BurialPlace,
    FatherIdent,
    FatherName,
    MotherIdent,
    MotherName,
    PartnerIdents,
    PartnerNames,
    Children,
    Residence,
    Education,
    Occupation,
    Religion,
    Nationality,
    Citizenship,
    Email,
    Phone,
    Web,
    Custom1,
    Custom2,
    Custom3,
    Custom4,
    Custom5,
    Groups,
    Note,
}

impl Column {
    /// Všechny sloupce v pořadí nabídky.
    pub const ALL: [Column; 40] = [
        Column::Ident,
        Column::Given,
        Column::Surname,
        Column::BirthSurname,
        Column::TitleBefore,
        Column::TitleAfter,
        Column::Sex,
        Column::Living,
        Column::BirthDate,
        Column::BirthPlace,
        Column::BaptismDate,
        Column::BaptismPlace,
        Column::DeathDate,
        Column::DeathPlace,
        Column::DeathCause,
        Column::BurialDate,
        Column::BurialPlace,
        Column::FatherIdent,
        Column::FatherName,
        Column::MotherIdent,
        Column::MotherName,
        Column::PartnerIdents,
        Column::PartnerNames,
        Column::Children,
        Column::Residence,
        Column::Education,
        Column::Occupation,
        Column::Religion,
        Column::Nationality,
        Column::Citizenship,
        Column::Email,
        Column::Phone,
        Column::Web,
        Column::Custom1,
        Column::Custom2,
        Column::Custom3,
        Column::Custom4,
        Column::Custom5,
        Column::Groups,
        Column::Note,
    ];

    /// Výchozí výběr sloupců (jako zaškrtnuté položky v Ancestry 1).
    pub const DEFAULT: [Column; 10] = [
        Column::Ident,
        Column::Given,
        Column::Surname,
        Column::BirthSurname,
        Column::Sex,
        Column::BirthDate,
        Column::BirthPlace,
        Column::DeathDate,
        Column::DeathPlace,
        Column::Occupation,
    ];

    pub fn label(self) -> String {
        crate::i18n::text(match self {
            Column::Ident => "table.ident",
            Column::Given => "table.given",
            Column::Surname => "table.surname",
            Column::BirthSurname => "table.birth_surname",
            Column::TitleBefore => "table.title_before",
            Column::TitleAfter => "table.title_after",
            Column::Sex => "table.sex",
            Column::Living => "table.living",
            Column::BirthDate => "table.birth_date",
            Column::BirthPlace => "table.birth_place",
            Column::BaptismDate => "table.baptism_date",
            Column::BaptismPlace => "table.baptism_place",
            Column::DeathDate => "table.death_date",
            Column::DeathPlace => "table.death_place",
            Column::DeathCause => "table.death_cause",
            Column::BurialDate => "table.burial_date",
            Column::BurialPlace => "table.burial_place",
            Column::FatherIdent => "table.father_ident",
            Column::FatherName => "table.father_name",
            Column::MotherIdent => "table.mother_ident",
            Column::MotherName => "table.mother_name",
            Column::PartnerIdents => "table.partner_idents",
            Column::PartnerNames => "table.partner_names",
            Column::Children => "table.children",
            Column::Residence => "table.residence",
            Column::Education => "table.education",
            Column::Occupation => "table.occupation",
            Column::Religion => "table.religion",
            Column::Nationality => "table.nationality",
            Column::Citizenship => "table.citizenship",
            Column::Email => "table.email",
            Column::Phone => "table.phone",
            Column::Web => "table.web",
            Column::Custom1 => "table.custom_1",
            Column::Custom2 => "table.custom_2",
            Column::Custom3 => "table.custom_3",
            Column::Custom4 => "table.custom_4",
            Column::Custom5 => "table.custom_5",
            Column::Groups => "table.groups",
            Column::Note => "table.note",
        })
        .to_string()
    }

    fn custom_index(self) -> Option<usize> {
        match self {
            Column::Custom1 => Some(1),
            Column::Custom2 => Some(2),
            Column::Custom3 => Some(3),
            Column::Custom4 => Some(4),
            Column::Custom5 => Some(5),
            _ => None,
        }
    }
}

/// Sloupec pro nabídku v okně exportu.
#[derive(Debug, Clone, Serialize)]
pub struct ColumnInfo {
    pub column: Column,
    pub label: String,
    pub default: bool,
}

/// Sloupce s popisky; uživatelská pole nesou název z rodokmenu, nepojmenovaná se nenabízejí,
/// pokud je nikdo nevyplnil.
pub fn columns(store: &Store) -> Result<Vec<ColumnInfo>, StoreError> {
    let used: Vec<String> = {
        let mut stmt = store.conn.prepare(
            "SELECT DISTINCT kind FROM person_attribute WHERE kind LIKE 'custom%' AND trim(value) <> ''",
        )?;
        stmt.query_map([], |r| r.get(0))?
            .collect::<Result<_, _>>()?
    };
    let mut out = Vec::new();
    for c in Column::ALL {
        let label = match c.custom_index() {
            Some(i) => match store.meta(&format!("custom{i}_label"))? {
                Some(l) if !l.trim().is_empty() => l,
                _ if used.contains(&format!("custom{i}")) => c.label().to_string(),
                _ => continue,
            },
            None => c.label().to_string(),
        };
        out.push(ColumnInfo {
            column: c,
            label,
            default: Column::DEFAULT.contains(&c),
        });
    }
    Ok(out)
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct TableOptions {
    pub columns: Vec<Column>,
    pub selection: Selection,
    /// První řádek s názvy sloupců.
    pub header: bool,
}

/// Hotová tabulka (záhlaví a řádky textu).
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Table {
    pub header: Vec<String>,
    pub rows: Vec<Vec<String>>,
}

fn first<'a>(events: &'a [CardEvent], kind: &str) -> Option<&'a CardEvent> {
    events
        .iter()
        .filter(|e| e.kind == kind)
        .max_by_key(|e| e.primary)
}

/// Text události pro buňku: popis, místo a datum (např. „učitel, Praha (1920–1935)“).
pub(crate) fn event_text(e: &CardEvent) -> String {
    let main = [e.description.trim(), e.place.trim()]
        .into_iter()
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join(", ");
    match (main.is_empty(), e.date.trim().is_empty()) {
        (_, true) => main,
        (true, false) => e.date.trim().to_string(),
        (false, false) => format!("{main} ({})", e.date.trim()),
    }
}

fn detail(e: Option<&CardEvent>, kind: &str) -> String {
    e.map(|e| {
        e.details
            .iter()
            .filter(|d| d.kind == kind)
            .map(|d| d.value.as_str())
            .collect::<Vec<_>>()
            .join(", ")
    })
    .unwrap_or_default()
}

fn attr(card: &PersonCard, kind: &str) -> String {
    card.attributes
        .iter()
        .filter(|a| a.kind == kind && !a.value.trim().is_empty())
        .map(|a| a.value.trim())
        .collect::<Vec<_>>()
        .join(", ")
}

fn cell(entry: &Entry, data: &Dataset, column: Column) -> String {
    let card = &entry.card;
    let s = &entry.summary;
    let ev = |kind| first(&card.events, kind);
    let date = |kind| ev(kind).map(|e| e.date.clone()).unwrap_or_default();
    let place = |kind| ev(kind).map(|e| e.place.clone()).unwrap_or_default();
    let all = |kind: &str| {
        card.events
            .iter()
            .filter(|e| e.kind == kind)
            .map(event_text)
            .filter(|t| !t.is_empty())
            .collect::<Vec<_>>()
            .join("; ")
    };
    let name = card
        .names
        .iter()
        .find(|n| n.kind == NameKind::Primary)
        .or(card.names.first());
    let parents = card.parents.first();
    let ident = |id| data.idents.get(&id).cloned().unwrap_or_default();
    match column {
        Column::Ident => s.ident.clone(),
        Column::Given => s.given.clone(),
        Column::Surname => s.surname.clone(),
        Column::BirthSurname => s.birth_surname.clone(),
        Column::TitleBefore => name.map(|n| n.prefix_title.clone()).unwrap_or_default(),
        Column::TitleAfter => name.map(|n| n.suffix_title.clone()).unwrap_or_default(),
        Column::Sex => match s.sex {
            Sex::Male => tr!("table.male"),
            Sex::Female => tr!("table.female"),
            Sex::Unknown => String::new(),
        },
        Column::Living => {
            if s.living {
                tr!("table.yes")
            } else {
                tr!("table.no")
            }
        }
        Column::BirthDate => date("birth"),
        Column::BirthPlace => place("birth"),
        Column::BaptismDate => date("baptism"),
        Column::BaptismPlace => place("baptism"),
        // Jako v Ancestry 1: u zemřelého bez data otazník, u žijícího nic.
        Column::DeathDate => match (s.living, date("death")) {
            (true, _) => String::new(),
            (false, d) if d.trim().is_empty() => "?".into(),
            (false, d) => d,
        },
        Column::DeathPlace => place("death"),
        Column::DeathCause => detail(ev("death"), "cause"),
        Column::BurialDate => date("burial"),
        Column::BurialPlace => place("burial"),
        Column::FatherIdent => parents
            .and_then(|p| p.father.as_ref())
            .map(|p| ident(p.id))
            .unwrap_or_default(),
        Column::FatherName => parents
            .and_then(|p| p.father.as_ref())
            .map(|p| p.name.clone())
            .unwrap_or_default(),
        Column::MotherIdent => parents
            .and_then(|p| p.mother.as_ref())
            .map(|p| ident(p.id))
            .unwrap_or_default(),
        Column::MotherName => parents
            .and_then(|p| p.mother.as_ref())
            .map(|p| p.name.clone())
            .unwrap_or_default(),
        Column::PartnerIdents => card
            .unions
            .iter()
            .filter_map(|u| u.partner.as_ref().map(|p| ident(p.id)))
            .collect::<Vec<_>>()
            .join(", "),
        Column::PartnerNames => card
            .unions
            .iter()
            .filter_map(|u| u.partner.as_ref().map(|p| p.name.clone()))
            .collect::<Vec<_>>()
            .join(", "),
        Column::Children => {
            let n: usize = card.unions.iter().map(|u| u.children.len()).sum();
            if n == 0 { String::new() } else { n.to_string() }
        }
        Column::Residence => all("residence"),
        Column::Education => all("education"),
        Column::Occupation => all("occupation"),
        Column::Religion => attr(card, "religion"),
        Column::Nationality => attr(card, "nationality"),
        Column::Citizenship => attr(card, "citizenship"),
        Column::Email => attr(card, "email"),
        Column::Phone => attr(card, "phone"),
        Column::Web => attr(card, "web"),
        Column::Custom1 | Column::Custom2 | Column::Custom3 | Column::Custom4 | Column::Custom5 => {
            attr(
                card,
                &format!("custom{}", column.custom_index().unwrap_or(1)),
            )
        }
        Column::Groups => card.groups.join("; "),
        Column::Note => card
            .notes
            .iter()
            .filter(|n| n.kind == "note")
            .map(|n| n.text.trim())
            .filter(|t| !t.is_empty())
            .collect::<Vec<_>>()
            .join("\n"),
    }
}

/// Sestaví tabulku vybraných osob. `limit` omezí počet řádků (náhled v okně).
pub fn build_table(
    store: &Store,
    options: &TableOptions,
    limit: Option<usize>,
) -> Result<Table, StoreError> {
    let data = Dataset::load(store, &options.selection)?;
    let labels = columns(store)?;
    let header = options
        .columns
        .iter()
        .map(|c| {
            labels
                .iter()
                .find(|l| l.column == *c)
                .map(|l| l.label.clone())
                .unwrap_or_else(|| c.label().to_string())
        })
        .collect();
    let rows = data
        .people
        .iter()
        .take(limit.unwrap_or(usize::MAX))
        .map(|e| options.columns.iter().map(|&c| cell(e, &data, c)).collect())
        .collect();
    Ok(Table { header, rows })
}

/// Oddělovač sloupců v CSV.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Delimiter {
    /// Středník – výchozí pro Excel v češtině.
    #[default]
    Semicolon,
    Comma,
    Tab,
    /// Mezera (jako v exportu TXT Ancestry 1).
    Space,
}

impl Delimiter {
    fn char(self) -> char {
        match self {
            Delimiter::Semicolon => ';',
            Delimiter::Comma => ',',
            Delimiter::Tab => '\t',
            Delimiter::Space => ' ',
        }
    }
}

impl Table {
    fn all_rows(&self, header: bool) -> impl Iterator<Item = &Vec<String>> {
        header
            .then_some(&self.header)
            .into_iter()
            .chain(self.rows.iter())
    }

    /// CSV v UTF-8 se značkou BOM, aby ho Excel otevřel se správnou diakritikou.
    pub fn to_csv(&self, delimiter: Delimiter, header: bool) -> Vec<u8> {
        let d = delimiter.char();
        let mut out = String::from("\u{feff}");
        for row in self.all_rows(header) {
            let line = row
                .iter()
                .map(|v| {
                    if v.contains([d, '"', '\n', '\r']) {
                        format!("\"{}\"", v.replace('"', "\"\""))
                    } else {
                        v.clone()
                    }
                })
                .collect::<Vec<_>>()
                .join(&d.to_string());
            out.push_str(&line);
            out.push_str("\r\n");
        }
        out.into_bytes()
    }

    /// Sešit XLSX s jedním listem: tučné záhlaví, ukotvený první řádek, filtr a šířky sloupců.
    pub fn to_xlsx(&self, header: bool, sheet_name: &str) -> std::io::Result<Vec<u8>> {
        let rows: Vec<&Vec<String>> = self.all_rows(header).collect();
        super::xlsx::write(&rows, header, self.header.len(), sheet_name)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn csv_quoting() {
        let t = Table {
            header: vec!["A".into(), "B".into()],
            rows: vec![vec!["x;y".into(), "řekl \"ahoj\"".into()]],
        };
        let csv = String::from_utf8(t.to_csv(Delimiter::Semicolon, true)).unwrap();
        assert_eq!(csv, "\u{feff}A;B\r\n\"x;y\";\"řekl \"\"ahoj\"\"\"\r\n");
        let csv = String::from_utf8(t.to_csv(Delimiter::Space, false)).unwrap();
        assert_eq!(csv, "\u{feff}x;y \"řekl \"\"ahoj\"\"\"\r\n");
        let csv = String::from_utf8(t.to_csv(Delimiter::Tab, false)).unwrap();
        assert_eq!(csv, "\u{feff}x;y\t\"řekl \"\"ahoj\"\"\"\r\n");
    }
}

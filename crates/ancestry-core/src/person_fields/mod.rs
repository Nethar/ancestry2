//! Údaje na kartě osoby: názvy vlastních údajů (v Ancestry 1 tlačítko „Definuj“).

use rusqlite::params;

use crate::store::{Store, StoreError};

/// Počet vlastních údajů osoby (`custom1` až `custom5`).
pub const CUSTOM_FIELDS: usize = 5;

impl Store {
    /// Názvy vlastních údajů 1–5 (prázdný text, pokud údaj pojmenovaný není).
    pub fn custom_labels(&self) -> Result<Vec<String>, StoreError> {
        (1..=CUSTOM_FIELDS)
            .map(|i| {
                self.meta(&format!("custom{i}_label"))
                    .map(Option::unwrap_or_default)
            })
            .collect()
    }

    /// Pojmenuje vlastní údaj `index` (1–5) v celém rodokmenu; jde vrátit tlačítkem Zpět.
    /// Prázdný název pojmenování zruší.
    pub fn set_custom_label(&mut self, index: usize, label: &str) -> Result<(), StoreError> {
        if !(1..=CUSTOM_FIELDS).contains(&index) {
            return Err(StoreError::Invalid(format!(
                "vlastní údaj {index} neexistuje"
            )));
        }
        let label = label.trim();
        let old = self.custom_labels()?[index - 1].clone();
        if old == label {
            return Ok(());
        }
        let key = format!("custom{index}_label");
        let step = if label.is_empty() {
            format!("Zrušení názvu vlastního údaje {index}")
        } else {
            format!("Název vlastního údaje {index}: {label}")
        };
        self.edit(&step, |conn| {
            if label.is_empty() {
                conn.execute("DELETE FROM meta WHERE key = ?1", [&key])?;
            } else {
                conn.execute(
                    "INSERT INTO meta (key, value) VALUES (?1, ?2)
                     ON CONFLICT(key) DO UPDATE SET value = excluded.value",
                    params![key, label],
                )?;
            }
            Ok(())
        })
    }
}

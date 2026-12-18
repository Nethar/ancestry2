//! Údaje o rodokmenu (název, autor, vytvořeno, spolupracovali, další údaje).

use serde::{Deserialize, Serialize};

use crate::store::{Store, StoreError};

/// Popisné údaje o rodokmenu, uložené v tabulce `meta`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct TreeInfo {
    pub name: String,
    pub author: String,
    /// Kdy rodokmen vznikl, volný text (např. „1998“ nebo „jaro 2004“).
    pub created: String,
    pub coworkers: String,
    pub note: String,
}

const KEYS: [&str; 5] = ["name", "author", "created", "coworkers", "note"];

impl TreeInfo {
    fn values(&self) -> [&str; 5] {
        [
            &self.name,
            &self.author,
            &self.created,
            &self.coworkers,
            &self.note,
        ]
    }
}

impl Store {
    pub fn tree_info(&self) -> Result<TreeInfo, StoreError> {
        let get = |k: &str| self.meta(k).map(Option::unwrap_or_default);
        Ok(TreeInfo {
            name: get("name")?,
            author: get("author")?,
            created: get("created")?,
            coworkers: get("coworkers")?,
            note: get("note")?,
        })
    }

    /// Uloží údaje o rodokmenu jako jeden krok, který jde vrátit.
    pub fn set_tree_info(&mut self, info: &TreeInfo) -> Result<(), StoreError> {
        if self.tree_info()? == *info {
            return Ok(());
        }
        self.edit(&tr!("history.edit_tree_info"), |conn| {
            for (key, value) in KEYS.iter().zip(info.values()) {
                let value = value.trim();
                if value.is_empty() {
                    conn.execute("DELETE FROM meta WHERE key = ?1", [key])?;
                } else {
                    conn.execute(
                        "INSERT INTO meta (key, value) VALUES (?1, ?2) \
                         ON CONFLICT(key) DO UPDATE SET value = excluded.value",
                        [key, &value],
                    )?;
                }
            }
            Ok(())
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn info_is_saved_and_undoable() {
        let mut store = Store::in_memory().unwrap();
        assert_eq!(store.tree_info().unwrap(), TreeInfo::default());
        let info = TreeInfo {
            name: "Rodokmen Novákových".into(),
            author: "Jan Novák".into(),
            created: "1998".into(),
            coworkers: "Marie Nováková".into(),
            note: "Podle matrik\nfary Lipník".into(),
        };
        store.set_tree_info(&info).unwrap();
        assert_eq!(store.tree_info().unwrap(), info);
        // beze změny nevznikne krok historie
        let steps = store.history_state();
        store.set_tree_info(&info).unwrap();
        assert_eq!(store.history_state(), steps);

        let cleared = TreeInfo {
            note: " ".into(),
            ..info.clone()
        };
        store.set_tree_info(&cleared).unwrap();
        assert_eq!(store.meta("note").unwrap(), None);
        store.undo().unwrap();
        assert_eq!(store.tree_info().unwrap(), info);
        store.undo().unwrap();
        assert_eq!(store.tree_info().unwrap(), TreeInfo::default());
    }
}

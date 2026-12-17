//! Soubor rodokmenu `.ancestry`: jedna databáze SQLite.

use std::path::Path;

use rusqlite::{Connection, OptionalExtension, params};
use thiserror::Error;

use crate::model::{Name, NameKind, Person, PersonId, Sex};

/// Verze schématu databáze. Zvyšuje se při každé změně tabulek.
pub const SCHEMA_VERSION: i64 = 1;

#[derive(Debug, Error)]
pub enum StoreError {
    #[error("chyba databáze: {0}")]
    Sqlite(#[from] rusqlite::Error),
    #[error("soubor má novější verzi formátu ({0}), než tento program umí ({SCHEMA_VERSION})")]
    TooNew(i64),
}

pub struct Store {
    conn: Connection,
}

const SCHEMA: &str = r#"
CREATE TABLE meta (key TEXT PRIMARY KEY, value TEXT NOT NULL);
CREATE TABLE person (
    id      INTEGER PRIMARY KEY,
    sex     TEXT NOT NULL DEFAULT 'U',
    living  INTEGER NOT NULL DEFAULT 1,
    note    TEXT NOT NULL DEFAULT ''
);
CREATE TABLE person_name (
    id           INTEGER PRIMARY KEY,
    person_id    INTEGER NOT NULL REFERENCES person(id) ON DELETE CASCADE,
    position     INTEGER NOT NULL,
    kind         TEXT NOT NULL,
    given        TEXT NOT NULL DEFAULT '',
    surname      TEXT NOT NULL DEFAULT '',
    prefix_title TEXT NOT NULL DEFAULT '',
    suffix_title TEXT NOT NULL DEFAULT ''
);
CREATE INDEX person_name_person ON person_name(person_id);
"#;

fn kind_code(k: NameKind) -> &'static str {
    match k {
        NameKind::Primary => "primary",
        NameKind::Birth => "birth",
        NameKind::Married => "married",
        NameKind::Nickname => "nickname",
    }
}

fn kind_from(code: &str) -> NameKind {
    match code {
        "birth" => NameKind::Birth,
        "married" => NameKind::Married,
        "nickname" => NameKind::Nickname,
        _ => NameKind::Primary,
    }
}

impl Store {
    /// Nový prázdný rodokmen v paměti (pro testy a neuložený rodokmen).
    pub fn in_memory() -> Result<Self, StoreError> {
        Self::init(Connection::open_in_memory()?)
    }

    /// Otevře existující soubor, nebo založí nový.
    pub fn open(path: impl AsRef<Path>) -> Result<Self, StoreError> {
        Self::init(Connection::open(path)?)
    }

    fn init(conn: Connection) -> Result<Self, StoreError> {
        conn.pragma_update(None, "foreign_keys", true)?;
        let version: i64 = conn.pragma_query_value(None, "user_version", |r| r.get(0))?;
        if version > SCHEMA_VERSION {
            return Err(StoreError::TooNew(version));
        }
        if version == 0 {
            conn.execute_batch(SCHEMA)?;
            conn.pragma_update(None, "user_version", SCHEMA_VERSION)?;
        }
        Ok(Self { conn })
    }

    pub fn add_person(
        &mut self,
        sex: Sex,
        names: &[Name],
        living: bool,
    ) -> Result<PersonId, StoreError> {
        let tx = self.conn.transaction()?;
        tx.execute(
            "INSERT INTO person (sex, living) VALUES (?1, ?2)",
            params![sex.code(), living],
        )?;
        let id = tx.last_insert_rowid();
        for (pos, n) in names.iter().enumerate() {
            tx.execute(
                "INSERT INTO person_name (person_id, position, kind, given, surname, prefix_title, suffix_title)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                params![id, pos as i64, kind_code(n.kind), n.given, n.surname, n.prefix_title, n.suffix_title],
            )?;
        }
        tx.commit()?;
        Ok(id)
    }

    pub fn person(&self, id: PersonId) -> Result<Option<Person>, StoreError> {
        let row = self
            .conn
            .query_row(
                "SELECT sex, living, note FROM person WHERE id = ?1",
                [id],
                |r| {
                    Ok((
                        r.get::<_, String>(0)?,
                        r.get::<_, bool>(1)?,
                        r.get::<_, String>(2)?,
                    ))
                },
            )
            .optional()?;
        let Some((sex, living, note)) = row else {
            return Ok(None);
        };
        let mut stmt = self.conn.prepare(
            "SELECT kind, given, surname, prefix_title, suffix_title
             FROM person_name WHERE person_id = ?1 ORDER BY position",
        )?;
        let names = stmt
            .query_map([id], |r| {
                Ok(Name {
                    kind: kind_from(&r.get::<_, String>(0)?),
                    given: r.get(1)?,
                    surname: r.get(2)?,
                    prefix_title: r.get(3)?,
                    suffix_title: r.get(4)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(Some(Person {
            id,
            sex: Sex::from_code(&sex),
            names,
            living,
            note,
        }))
    }

    pub fn person_ids(&self) -> Result<Vec<PersonId>, StoreError> {
        let mut stmt = self.conn.prepare("SELECT id FROM person ORDER BY id")?;
        let ids = stmt
            .query_map([], |r| r.get(0))?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(ids)
    }
}

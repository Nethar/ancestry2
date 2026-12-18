//! Spojování rodokmenů: údaje míst (typ, souřadnice, poznámka, jiné názvy a nadřazené
//! místo) z druhého rodokmenu doplní stejnojmenná místa tohoto, nic nepřepíšou.

use std::collections::HashMap;

use rusqlite::{Connection, OptionalExtension, params};

use crate::store::StoreError;

/// Jiný název: název, jazyk, od roku, do roku.
type AltName = (String, Option<String>, Option<i32>, Option<i32>);

struct OtherPlace {
    name: String,
    kind: Option<String>,
    coords: Option<(f64, f64)>,
    note: Option<String>,
    parent: Option<i64>,
}

struct Copier<'a> {
    conn: &'a Connection,
    other_conn: &'a Connection,
    places: HashMap<i64, OtherPlace>,
    /// místo druhého rodokmenu → místo tohoto (už zpracované)
    done: HashMap<i64, i64>,
}

impl Copier<'_> {
    /// Místo tohoto rodokmenu pro místo druhého: doplní mu chybějící údaje, případně
    /// ho založí (jen nadřazená místa, `create`).
    fn copy(&mut self, other: i64, create: bool, depth: usize) -> Result<Option<i64>, StoreError> {
        if let Some(&id) = self.done.get(&other) {
            return Ok(Some(id));
        }
        let Some(p) = self.places.get(&other) else {
            return Ok(None);
        };
        let (name, kind, coords, note, parent) = (
            p.name.clone(),
            p.kind.clone(),
            p.coords,
            p.note.clone(),
            p.parent,
        );
        let existing: Option<i64> = self
            .conn
            .query_row("SELECT id FROM place WHERE name = ?1", [&name], |r| {
                r.get(0)
            })
            .optional()?;
        let id = match existing {
            Some(id) => id,
            None if create => {
                self.conn
                    .execute("INSERT INTO place (name) VALUES (?1)", [&name])?;
                self.conn.last_insert_rowid()
            }
            None => return Ok(None),
        };
        self.done.insert(other, id);
        self.conn.execute(
            "UPDATE place SET kind = coalesce(kind, ?2),
                 note = CASE WHEN coalesce(note, '') = '' THEN ?3 ELSE note END
             WHERE id = ?1",
            params![id, kind, note],
        )?;
        if let Some((lat, lon)) = coords {
            self.conn.execute(
                "UPDATE place SET lat = ?2, lon = ?3 WHERE id = ?1 AND lat IS NULL",
                params![id, lat, lon],
            )?;
        }
        let names: Vec<AltName> = self
            .other_conn
            .prepare("SELECT name, lang, from_year, to_year FROM place_name WHERE place_id = ?1")?
            .query_map([other], |r| {
                Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?))
            })?
            .collect::<Result<_, _>>()?;
        for (n, lang, from, to) in names {
            self.conn.execute(
                "INSERT INTO place_name (place_id, name, lang, from_year, to_year)
                 SELECT ?1, ?2, ?3, ?4, ?5 WHERE NOT EXISTS
                   (SELECT 1 FROM place_name WHERE place_id = ?1 AND name = ?2)",
                params![id, n, lang, from, to],
            )?;
        }
        let has_parent: bool = self.conn.query_row(
            "SELECT parent IS NOT NULL FROM place WHERE id = ?1",
            [id],
            |r| r.get(0),
        )?;
        if let Some(op) = parent
            && !has_parent
            && depth < 30
            && let Some(pid) = self.copy(op, true, depth + 1)?
            && pid != id
            && !super::ancestors(self.conn, pid)?.contains(&id)
        {
            self.conn
                .execute("UPDATE place SET parent = ?2 WHERE id = ?1", [id, pid])?;
        }
        Ok(Some(id))
    }
}

/// Doplní údaje míst z druhého rodokmenu ke stejnojmenným místům tohoto.
pub(crate) fn copy_details(conn: &Connection, other_conn: &Connection) -> Result<(), StoreError> {
    let places: HashMap<i64, OtherPlace> = other_conn
        .prepare("SELECT id, name, kind, lat, lon, note, parent FROM place")?
        .query_map([], |r| {
            let lat: Option<f64> = r.get(3)?;
            let lon: Option<f64> = r.get(4)?;
            Ok((
                r.get(0)?,
                OtherPlace {
                    name: r.get(1)?,
                    kind: r.get(2)?,
                    coords: lat.zip(lon),
                    note: r.get(5)?,
                    parent: r.get(6)?,
                },
            ))
        })?
        .collect::<Result<_, _>>()?;
    let mut ids: Vec<i64> = places.keys().copied().collect();
    ids.sort();
    let mut c = Copier {
        conn,
        other_conn,
        places,
        done: HashMap::new(),
    };
    for id in ids {
        c.copy(id, false, 0)?;
    }
    Ok(())
}

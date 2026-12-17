//! Souřadnice bez internetu: přibalený seznam obcí, jejich částí, okresů a krajů
//! Česka a Slovenska (data GeoNames, CC BY 4.0; viz `data/README.md`).

use std::collections::HashMap;
use std::io::Read;
use std::sync::OnceLock;

use serde::Serialize;

use super::PlaceName;
use crate::search::fold;
use crate::store::{Store, StoreError};

const DATA: &[u8] = include_bytes!("../../data/gazetteer.zip");

/// Místo ze seznamu obcí.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct GazetteerHit {
    pub name: String,
    pub lat: f64,
    pub lon: f64,
    /// Druh místa (kód jako v `PLACE_KINDS`).
    pub kind: String,
    /// Okres („okres Kladno“), u okresů a krajů prázdný.
    pub district: String,
    /// Kraj („Středočeský kraj“).
    pub region: String,
    /// Stát (CZ, SK).
    pub country: String,
    pub population: u32,
    /// Další názvy (historické, cizojazyčné).
    pub names: Vec<PlaceName>,
}

struct Entry {
    hit: GazetteerHit,
    /// Složené tvary hlavního a dalších názvů pro hledání.
    keys: Vec<String>,
    /// Složený okres a kraj (pro upřesnění „Lhota, Kladno“).
    area: String,
}

struct Index {
    entries: Vec<Entry>,
    by_key: HashMap<String, Vec<usize>>,
}

fn index() -> &'static Index {
    static INDEX: OnceLock<Index> = OnceLock::new();
    INDEX.get_or_init(|| {
        load().unwrap_or(Index {
            entries: Vec::new(),
            by_key: HashMap::new(),
        })
    })
}

fn load() -> Option<Index> {
    let mut zip = zip::ZipArchive::new(std::io::Cursor::new(DATA)).ok()?;
    let mut text = String::new();
    zip.by_name("places.tsv")
        .ok()?
        .read_to_string(&mut text)
        .ok()?;
    let mut entries = Vec::new();
    let mut by_key: HashMap<String, Vec<usize>> = HashMap::new();
    for line in text.lines() {
        let f: Vec<&str> = line.split('\t').collect();
        if f.len() < 9 {
            continue;
        }
        let (Ok(lat), Ok(lon)) = (f[1].parse::<f64>(), f[2].parse::<f64>()) else {
            continue;
        };
        let country = f[6].to_string();
        let names: Vec<PlaceName> = f[8]
            .split('|')
            .filter(|s| !s.is_empty())
            .map(|s| {
                let mut p = s.split('~');
                PlaceName {
                    name: p.next().unwrap_or_default().to_string(),
                    lang: p.next().unwrap_or_default().to_string(),
                    from_year: p.next().and_then(|y| y.get(..4)?.parse().ok()),
                    to_year: p.next().and_then(|y| y.get(..4)?.parse().ok()),
                }
            })
            .collect();
        let population: u32 = f[7].parse().unwrap_or(0);
        // GeoNames značí většinu měst jen jako obydlené místo; větší je nejspíš město
        let kind = match f[3] {
            "village" if population >= 5000 => "town",
            k => k,
        };
        let hit = GazetteerHit {
            name: f[0].to_string(),
            lat,
            lon,
            kind: kind.to_string(),
            district: district_name(f[4], &country),
            region: region_name(f[5], &country),
            country,
            population,
            names,
        };
        let mut keys = vec![fold(&hit.name)];
        keys.extend(hit.names.iter().map(|n| fold(&n.name)));
        keys.dedup();
        let area = fold(&format!("{} {}", hit.district, hit.region));
        let i = entries.len();
        for k in &keys {
            by_key.entry(k.clone()).or_default().push(i);
        }
        entries.push(Entry { hit, keys, area });
    }
    Some(Index { entries, by_key })
}

/// „Okres Kladno“ i „Kladno“ → „okres Kladno“.
fn district_name(raw: &str, country: &str) -> String {
    let raw = raw.trim();
    if raw.is_empty() {
        return String::new();
    }
    let base = raw
        .strip_prefix("Okres ")
        .or_else(|| raw.strip_prefix("okres "))
        .unwrap_or(raw);
    let _ = country;
    format!("okres {base}")
}

/// Úřední název kraje („Liberecký“ → „Liberecký kraj“, „Banskobystrický“ → „Banskobystrický kraj“).
fn region_name(raw: &str, _country: &str) -> String {
    let raw = raw.trim();
    if raw.is_empty() || raw.to_lowercase().contains("kraj") || raw.starts_with("Hlavní město") {
        raw.to_string()
    } else {
        format!("{raw} kraj")
    }
}

/// Najde místo v seznamu obcí. Dotaz je název místa, za čárkou může být upřesnění
/// (okres, kraj): „Lhota, Kladno“. Nejdřív přesné shody hlavního názvu, pak dalších
/// názvů; v rámci nich shody s upřesněním a větší obce dřív.
pub fn lookup(query: &str, limit: usize) -> Vec<GazetteerHit> {
    let mut parts = query.split(',');
    let name = fold(parts.next().unwrap_or_default().trim());
    if name.is_empty() {
        return Vec::new();
    }
    let hint: Vec<String> = parts
        .map(|p| fold(p.trim()))
        .filter(|p| !p.is_empty())
        .collect();
    let idx = index();
    let Some(found) = idx.by_key.get(&name) else {
        return Vec::new();
    };
    let mut scored: Vec<(i64, &Entry)> = found
        .iter()
        .map(|&i| {
            let e = &idx.entries[i];
            let main = (e.keys[0] == name) as i64;
            let hinted = hint
                .iter()
                .filter(|h| {
                    e.area.contains(h.as_str())
                        || h.split_whitespace()
                            .filter(|w| *w != "okres" && *w != "kraj" && *w != "okr")
                            .any(|w| w.len() > 2 && e.area.contains(w))
                })
                .count() as i64;
            let kind = match e.hit.kind.as_str() {
                "town" | "village" => 2,
                "part" => 1,
                _ => 0,
            };
            (hinted * 1000 + main * 100 + kind * 10, e)
        })
        .collect();
    scored.sort_by(|a, b| {
        b.0.cmp(&a.0)
            .then_with(|| b.1.hit.population.cmp(&a.1.hit.population))
    });
    scored
        .into_iter()
        .take(limit)
        .map(|(_, e)| e.hit.clone())
        .collect()
}

/// Návrh souřadnic pro místo rodokmenu bez souřadnic.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct CoordinateProposal {
    pub place: i64,
    pub place_name: String,
    /// Počet událostí s místem.
    pub events: usize,
    pub hit: GazetteerHit,
    /// Seznam obcí zná víc míst tohoto názvu; navržené je to nejpravděpodobnější.
    pub ambiguous: bool,
}

impl Store {
    /// Navrhne souřadnice pro místa bez souřadnic podle seznamu obcí.
    pub fn coordinate_proposals(&self) -> Result<Vec<CoordinateProposal>, StoreError> {
        let mut out = Vec::new();
        for p in self.places_overview()? {
            if p.data.lat.is_some() {
                continue;
            }
            let mut query = p.data.name.clone();
            // upřesnění z nadřazených míst („Lhota“ v okrese Kladno)
            for parent in &p.parents {
                query.push_str(", ");
                query.push_str(parent);
            }
            let hits = lookup(&query, 2);
            let Some(hit) = hits.first() else {
                continue;
            };
            // víc stejně pojmenovaných míst: jednoznačné jen při upřesnění nadřazeným
            // místem nebo když je první místo mnohem větší (Tábor proti osadě Tábor)
            let ambiguous = match hits.get(1) {
                None => false,
                Some(_) if query.contains(',') => false,
                Some(second) => second.population.saturating_mul(20) >= hit.population.max(1),
            };
            out.push(CoordinateProposal {
                place: p.id,
                place_name: p.data.name,
                events: p.events,
                ambiguous,
                hit: hit.clone(),
            });
        }
        Ok(out)
    }

    /// Doplní souřadnice (a druh, pokud chybí) více místům najednou, jedním krokem historie.
    pub fn set_place_coordinates(
        &mut self,
        items: &[(i64, f64, f64, String)],
    ) -> Result<(), StoreError> {
        if items.is_empty() {
            return Ok(());
        }
        for (_, lat, lon, _) in items {
            if !(-90.0..=90.0).contains(lat) || !(-180.0..=180.0).contains(lon) {
                return Err(StoreError::Invalid(tr!("places.bad_coords")));
            }
        }
        self.edit(&trn!("history.place_coords", items.len() as i64), |conn| {
            for (id, lat, lon, kind) in items {
                conn.execute(
                    "UPDATE place SET lat = ?2, lon = ?3, kind = coalesce(kind, nullif(?4,''))
                         WHERE id = ?1",
                    rusqlite::params![id, lat, lon, kind],
                )?;
            }
            Ok(())
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn data_loads_and_finds_places() {
        assert!(index().entries.len() > 20_000);
        let praha = &lookup("Praha", 1)[0];
        assert_eq!(praha.country, "CZ");
        assert!((praha.lat - 50.08).abs() < 0.1);
        // historický název
        let ostrava = &lookup("Mährisch-Ostrau", 1)[0];
        assert_eq!(ostrava.name, "Ostrava");
        // bez diakritiky a s upřesněním okresu
        let lhota = &lookup("lhota, kladno", 1)[0];
        assert_eq!(lhota.name, "Lhota");
        assert!(lhota.district.contains("Kladno"), "{lhota:?}");
        assert!(lookup("Neexistujícíves", 5).is_empty());
        // kraje mají úřední tvar
        assert!(index().entries.iter().all(|e| e.hit.region.is_empty()
            || e.hit.region.to_lowercase().contains("kraj")
            || e.hit.region.contains("Praha")));
    }
}

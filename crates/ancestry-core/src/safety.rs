//! Bezpečné ukládání a zálohy. Žádný zápis nesmí zničit poslední funkční
//! stav rodokmenu: kopie se zapisují do dočasného souboru, ověří se a teprve
//! potom atomicky nahradí cíl. Zálohy se průběžně otáčejí.

use std::path::{Path, PathBuf};
use std::time::SystemTime;

use rusqlite::{Connection, OpenFlags};

use crate::store::{APPLICATION_ID, Store, StoreError};

/// Ověří, že soubor je nepoškozený rodokmen Ancestry 2.
pub fn verify_file(path: &Path) -> Result<(), StoreError> {
    let conn = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    let app_id: i32 = conn.pragma_query_value(None, "application_id", |r| r.get(0))?;
    if app_id != APPLICATION_ID {
        return Err(StoreError::NotAncestry);
    }
    check_integrity(&conn)
}

pub(crate) fn check_integrity(conn: &Connection) -> Result<(), StoreError> {
    let result: String = conn
        .query_row("PRAGMA quick_check", [], |r| r.get(0))
        .map_err(|e| StoreError::Damaged(e.to_string()))?;
    if result == "ok" {
        Ok(())
    } else {
        Err(StoreError::Damaged(result))
    }
}

fn sync_file(path: &Path) -> std::io::Result<()> {
    // Zápis na disk (FlushFileBuffers) chce na Windows právo zápisu; jen pro čtení
    // skončí „přístup odepřen“ a uložení by se nepovedlo. Obsah se tím nemění.
    std::fs::OpenOptions::new()
        .write(true)
        .open(path)?
        .sync_all()
}

fn sync_dir(dir: &Path) {
    // Na Unixu zajistí, že přejmenování přežije výpadek proudu; na Windows nejde a není potřeba.
    #[cfg(unix)]
    if let Ok(d) = std::fs::File::open(dir) {
        let _ = d.sync_all();
    }
    #[cfg(not(unix))]
    let _ = dir;
}

/// Dočasný soubor ve stejné složce jako cíl (kvůli atomickému přejmenování).
fn temp_beside(target: &Path) -> PathBuf {
    let name = target
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| "rodokmen".into());
    let nanos = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .map(|d| d.subsec_nanos())
        .unwrap_or(0);
    target.with_file_name(format!(".{name}.{}-{nanos}.tmp", std::process::id()))
}

/// Zapíše soubor atomicky: celý obsah do dočasného souboru, ten nahradí cíl.
/// Při chybě (plný disk, pád) zůstane cíl nedotčený.
pub fn write_atomic(
    target: &Path,
    write: impl FnOnce(&Path) -> Result<(), StoreError>,
) -> Result<(), StoreError> {
    let tmp = temp_beside(target);
    let result = (|| {
        write(&tmp)?;
        sync_file(&tmp)?;
        std::fs::rename(&tmp, target)?;
        if let Some(dir) = target.parent() {
            sync_dir(dir);
        }
        Ok(())
    })();
    if result.is_err() {
        std::fs::remove_file(&tmp).ok();
    }
    result
}

/// Zapíše bajty atomicky (exporty, texty).
pub fn write_bytes_atomic(target: &Path, data: &[u8]) -> Result<(), StoreError> {
    write_atomic(target, |tmp| Ok(std::fs::write(tmp, data)?))
}

impl Store {
    /// Kopie celého rodokmenu do souboru: přes dočasný soubor, ověřená,
    /// teprve potom nahradí cíl. Původní soubor v cíli se při chybě nezmění.
    pub fn save_as(&self, path: impl AsRef<Path>) -> Result<(), StoreError> {
        let path = path.as_ref();
        write_atomic(path, |tmp| {
            self.conn
                .execute("VACUUM INTO ?1", [tmp.to_string_lossy()])?;
            verify_file(tmp)
        })
    }
}

/// Zálohy jednoho rodokmenu ve složce záloh.
pub struct Backups {
    dir: PathBuf,
    stem: String,
}

/// Záloha v seznamu.
#[derive(Debug, Clone, serde::Serialize)]
pub struct BackupInfo {
    pub path: String,
    /// Čas pořízení `YYYY-MM-DD HH:MM:SS` (UTC).
    pub created: String,
    pub size: u64,
}

impl Backups {
    /// `root` je složka záloh programu, `tree_path` cesta k rodokmenu.
    pub fn new(root: &Path, tree_path: &Path) -> Self {
        let name = tree_path
            .file_stem()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_else(|| "rodokmen".into());
        // stejnojmenné rodokmeny z různých složek se nesmí plést
        let full = tree_path.to_string_lossy();
        let hash = full.bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, b| {
            (h ^ b as u64).wrapping_mul(0x100_0000_01b3)
        });
        let stem: String = name
            .chars()
            .map(|c| if "\\/:*?\"<>|".contains(c) { '_' } else { c })
            .collect();
        Backups {
            dir: root.join(format!("{stem}-{:08x}", hash as u32)),
            stem,
        }
    }

    pub fn dir(&self) -> &Path {
        &self.dir
    }

    /// Seznam záloh od nejnovější.
    pub fn list(&self) -> Vec<BackupInfo> {
        let mut out: Vec<BackupInfo> = std::fs::read_dir(&self.dir)
            .into_iter()
            .flatten()
            .flatten()
            .filter_map(|e| {
                let name = e.file_name().to_string_lossy().into_owned();
                let stamp = name
                    .strip_prefix(&format!("{} ", self.stem))?
                    .strip_suffix(".ancestry")?
                    .to_string();
                if stamp.len() != 19 {
                    return None;
                }
                let created = format!("{} {}", &stamp[..10], stamp[11..].replace('-', ":"));
                Some(BackupInfo {
                    path: e.path().to_string_lossy().into_owned(),
                    created,
                    size: e.metadata().map(|m| m.len()).unwrap_or(0),
                })
            })
            .collect();
        out.sort_by(|a, b| b.created.cmp(&a.created));
        out
    }

    /// Pořídí zálohu a smaže staré: ponechá posledních `recent` záloh a k tomu
    /// nejnovější zálohu z každého z posledních `daily` dnů.
    pub fn create(
        &self,
        store: &Store,
        recent: usize,
        daily: usize,
    ) -> Result<PathBuf, StoreError> {
        std::fs::create_dir_all(&self.dir)?;
        let now = crate::edit::now_iso();
        // 2026-12-17T13:40:05Z → 2026-12-17 13-40-05
        let stamp = format!("{} {}", &now[..10], now[11..19].replace(':', "-"));
        let path = self.dir.join(format!("{} {stamp}.ancestry", self.stem));
        store.save_as(&path)?;
        self.rotate(recent, daily);
        Ok(path)
    }

    fn rotate(&self, recent: usize, daily: usize) {
        let list = self.list();
        let mut keep_days: Vec<&str> = Vec::new();
        for (i, b) in list.iter().enumerate() {
            let day = &b.created[..10];
            let keep = i < recent || (!keep_days.contains(&day) && keep_days.len() < daily);
            if !keep_days.contains(&day) {
                keep_days.push(day);
            }
            if !keep {
                std::fs::remove_file(&b.path).ok();
            }
        }
    }

    /// Obnoví rodokmen ze zálohy: současný soubor (i poškozený) se nejdřív
    /// odloží mezi zálohy, potom ho atomicky nahradí ověřená záloha.
    pub fn restore(&self, backup: &Path, tree_path: &Path) -> Result<(), StoreError> {
        verify_file(backup)?;
        if tree_path.exists() {
            std::fs::create_dir_all(&self.dir)?;
            let now = crate::edit::now_iso();
            let aside = self.dir.join(format!(
                "{} před obnovením {} {}.ancestry",
                self.stem,
                &now[..10],
                now[11..19].replace(':', "-")
            ));
            std::fs::copy(tree_path, aside)?;
        }
        write_atomic(tree_path, |tmp| {
            std::fs::copy(backup, tmp)?;
            verify_file(tmp)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Atomický zápis nový soubor vytvoří a existující nahradí; dočasný soubor nezůstane.
    /// Běží i na Windows (testy ovládání), kde `sync_file` potřebuje právo zápisu.
    #[test]
    fn atomic_write_creates_and_replaces() {
        let dir = std::env::temp_dir().join(format!("ancestry-atomic-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let target = dir.join("výstup.txt");
        write_bytes_atomic(&target, b"prvni").unwrap();
        assert_eq!(std::fs::read(&target).unwrap(), b"prvni");
        write_bytes_atomic(&target, b"druhy obsah").unwrap();
        assert_eq!(std::fs::read(&target).unwrap(), b"druhy obsah");
        let left: Vec<_> = std::fs::read_dir(&dir).unwrap().flatten().collect();
        assert_eq!(left.len(), 1, "zůstal dočasný soubor");
        std::fs::remove_dir_all(&dir).ok();
    }
}

//! Bezpečné ukládání a zálohy. Žádný zápis nesmí zničit poslední funkční
//! stav rodokmenu: kopie se zapisují do dočasného souboru, ověří se a teprve
//! potom atomicky nahradí cíl. Zálohy se průběžně otáčejí.

use std::path::{Path, PathBuf};
use std::time::SystemTime;

use rusqlite::{Connection, OpenFlags};

use crate::store::{APPLICATION_ID, Store, StoreError};

/// Hlavička nezašifrovaného souboru SQLite.
const SQLITE_HEADER: &[u8; 16] = b"SQLite format 3\0";

/// Je soubor zašifrovaný heslem? Zašifrovaný soubor SQLCipher nemá čitelnou
/// hlavičku SQLite. Prázdný nebo neexistující soubor zašifrovaný není.
pub fn is_encrypted(path: &Path) -> bool {
    use std::io::Read;
    let mut head = [0u8; 16];
    match std::fs::File::open(path).and_then(|mut f| f.read_exact(&mut head)) {
        Ok(()) => &head != SQLITE_HEADER,
        Err(_) => false,
    }
}

/// Nastaví heslo spojení se zašifrovaným souborem (musí být první příkaz).
pub(crate) fn apply_key(conn: &Connection, password: &str) -> Result<(), StoreError> {
    // špatné heslo je běžná situace, SQLCipher ho nemá vypisovat jako chybu
    let _ = conn.execute_batch("PRAGMA cipher_log_level = NONE;");
    conn.pragma_update(None, "key", password)?;
    Ok(())
}

/// Ověří, že soubor je nepoškozený rodokmen Ancestry 2 bez hesla.
pub fn verify_file(path: &Path) -> Result<(), StoreError> {
    verify_file_with(path, None)
}

/// Ověří, že soubor je nepoškozený rodokmen Ancestry 2; zašifrovaný se otevře heslem.
pub fn verify_file_with(path: &Path, password: Option<&str>) -> Result<(), StoreError> {
    let encrypted = is_encrypted(path);
    let conn = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    if encrypted {
        apply_key(&conn, password.ok_or(StoreError::PasswordRequired)?)?;
    }
    let app_id: i32 = conn
        .pragma_query_value(None, "application_id", |r| r.get(0))
        .map_err(|e| match e.sqlite_error_code() {
            Some(rusqlite::ErrorCode::NotADatabase) if encrypted => StoreError::WrongPassword,
            _ => StoreError::Sqlite(e),
        })?;
    if app_id != APPLICATION_ID {
        return Err(StoreError::NotAncestry);
    }
    check_integrity(&conn)
}

/// Zkopíruje celou databázi spojení do nového souboru `target`, zašifrovaného
/// heslem `password` (nebo bez hesla). Soubor `target` nesmí existovat.
fn export_conn(
    conn: &Connection,
    target: &Path,
    password: Option<&str>,
    source_encrypted: bool,
) -> Result<(), StoreError> {
    if password.is_none() && !source_encrypted {
        conn.execute("VACUUM INTO ?1", [target.to_string_lossy()])?;
        return Ok(());
    }
    conn.execute(
        "ATTACH DATABASE ?1 AS export KEY ?2",
        rusqlite::params![target.to_string_lossy(), password.unwrap_or("")],
    )?;
    let result = (|| -> Result<(), StoreError> {
        conn.query_row("SELECT sqlcipher_export('export')", [], |_| Ok(()))?;
        // verzi a značku formátu sqlcipher_export nepřenáší vždy, proto výslovně
        let version: i64 = conn.pragma_query_value(None, "user_version", |r| r.get(0))?;
        let app_id: i32 = conn.pragma_query_value(None, "application_id", |r| r.get(0))?;
        conn.pragma_update(Some("export"), "user_version", version)?;
        conn.pragma_update(Some("export"), "application_id", app_id)?;
        Ok(())
    })();
    let detached = conn.execute("DETACH DATABASE export", []);
    result?;
    detached?;
    Ok(())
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
    /// Je-li rodokmen chráněný heslem, je zašifrovaná i kopie.
    pub fn save_as(&self, path: impl AsRef<Path>) -> Result<(), StoreError> {
        let path = path.as_ref();
        let password = self.password.as_deref();
        write_atomic(path, |tmp| {
            self.export_to(tmp, password)?;
            verify_file_with(tmp, password)
        })
    }

    /// Kopie celé databáze v paměti (nezašifrovaná, nic se nezapisuje na disk).
    /// SQLCipher nedovolí zálohovací rozhraní u zašifrovaného souboru, proto se
    /// zašifrovaný soubor připojí k nové databázi a zkopíruje přes `sqlcipher_export`.
    pub(crate) fn copy_to_memory(&self) -> Result<Connection, StoreError> {
        let mut conn = Connection::open_in_memory()?;
        let file = self
            .conn
            .path()
            .filter(|p| !p.is_empty())
            .map(str::to_string);
        match (&self.password, file) {
            (Some(password), Some(file)) => {
                conn.execute(
                    "ATTACH DATABASE ?1 AS source KEY ?2",
                    rusqlite::params![file, password],
                )?;
                let result = (|| -> Result<(), StoreError> {
                    conn.query_row("SELECT sqlcipher_export('main', 'source')", [], |_| Ok(()))?;
                    let version: i64 = self
                        .conn
                        .pragma_query_value(None, "user_version", |r| r.get(0))?;
                    let app_id: i32 =
                        self.conn
                            .pragma_query_value(None, "application_id", |r| r.get(0))?;
                    conn.pragma_update(None, "user_version", version)?;
                    conn.pragma_update(None, "application_id", app_id)?;
                    Ok(())
                })();
                let detached = conn.execute("DETACH DATABASE source", []);
                result?;
                detached?;
            }
            _ => {
                let backup = rusqlite::backup::Backup::new(&self.conn, &mut conn)?;
                backup.run_to_completion(256, std::time::Duration::ZERO, None)?;
            }
        }
        Ok(conn)
    }

    /// Celá databáze do nového souboru s daným heslem.
    fn export_to(&self, target: &Path, password: Option<&str>) -> Result<(), StoreError> {
        // s heslem se vždy kopíruje přes sqlcipher_export (VACUUM INTO by kopii
        // nezašifroval jinak); u neuloženého rodokmenu to funguje stejně
        export_conn(&self.conn, target, password, self.password.is_some())
    }

    /// Nastaví, změní nebo zruší (`None`) heslo rodokmenu uloženého v `path`.
    ///
    /// Postup je bezpečný proti pádu: rodokmen se s novým heslem zapíše do
    /// dočasného souboru, ten se ověří a teprve potom atomicky nahradí původní.
    /// Do té chvíle zůstává původní soubor beze změny a čitelný starým heslem.
    /// Neuložený rodokmen (`path` = `None`) si heslo jen zapamatuje pro uložení.
    pub fn set_password(
        &mut self,
        path: Option<&Path>,
        password: Option<&str>,
    ) -> Result<(), StoreError> {
        if password.is_some_and(|p| p.is_empty()) {
            return Err(StoreError::Invalid("Heslo nesmí být prázdné.".into()));
        }
        let Some(path) = path else {
            self.password = password.map(str::to_string);
            return Ok(());
        };
        let tmp = self.prepare_password_change(path, password)?;
        self.commit_password_change(path, &tmp, password)
    }

    /// První krok změny hesla: ověřená kopie s novým heslem vedle souboru.
    pub(crate) fn prepare_password_change(
        &self,
        path: &Path,
        password: Option<&str>,
    ) -> Result<PathBuf, StoreError> {
        let tmp = temp_beside(path);
        let result = (|| {
            self.export_to(&tmp, password)?;
            sync_file(&tmp)?;
            verify_file_with(&tmp, password)
        })();
        match result {
            Ok(()) => Ok(tmp),
            Err(e) => {
                std::fs::remove_file(&tmp).ok();
                Err(e)
            }
        }
    }

    /// Druhý krok změny hesla: zavřít soubor, nahradit ho kopií a znovu otevřít.
    /// (Na Windows nejde nahradit soubor, který je otevřený.)
    pub(crate) fn commit_password_change(
        &mut self,
        path: &Path,
        tmp: &Path,
        password: Option<&str>,
    ) -> Result<(), StoreError> {
        let old_password = self.password.clone();
        let placeholder = Connection::open_in_memory()?;
        let conn = std::mem::replace(&mut self.conn, placeholder);
        if let Err((conn, e)) = conn.close() {
            self.conn = conn;
            std::fs::remove_file(tmp).ok();
            return Err(e.into());
        }
        if let Err(e) = std::fs::rename(tmp, path) {
            std::fs::remove_file(tmp).ok();
            // původní soubor zůstal, otevře se znovu se starým heslem
            let reopened = Store::open_with_password(path, old_password.as_deref())?;
            self.conn = reopened.conn;
            return Err(e.into());
        }
        if let Some(dir) = path.parent() {
            sync_dir(dir);
        }
        let reopened = Store::open_with_password(path, password)?;
        self.conn = reopened.conn;
        self.password = password.map(str::to_string);
        Ok(())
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
    /// Stav rodokmenu odložený těsně před obnovením jiné zálohy.
    pub before_restore: bool,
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
                let rest = name
                    .strip_prefix(&format!("{} ", self.stem))?
                    .strip_suffix(".ancestry")?;
                // Název končí časem pořízení; text před ním (v jazyce programu) mají
                // stavy odložené při obnovení. I ty jdou obnovit (vrátit obnovení zpět).
                let split = rest.len().checked_sub(19)?;
                if !rest.is_char_boundary(split) {
                    return None;
                }
                let (label, stamp) = rest.split_at(split);
                let before_restore = !label.is_empty();
                // 2026-12-17 13-40-05
                let ok = stamp.bytes().enumerate().all(|(i, b)| match i {
                    4 | 7 | 13 | 16 => b == b'-',
                    10 => b == b' ',
                    _ => b.is_ascii_digit(),
                });
                if !ok {
                    return None;
                }
                let created = format!("{} {}", &stamp[..10], stamp[11..].replace('-', ":"));
                Some(BackupInfo {
                    path: e.path().to_string_lossy().into_owned(),
                    created,
                    size: e.metadata().map(|m| m.len()).unwrap_or(0),
                    before_restore,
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
        // stav odložený před obnovením se nemaže sám (může to být jediná kopie poškozeného souboru)
        let list: Vec<BackupInfo> = self
            .list()
            .into_iter()
            .filter(|b| !b.before_restore)
            .collect();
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
    /// Zálohu chráněnou heslem lze obnovit jen s heslem, které platilo v době zálohy.
    pub fn restore(
        &self,
        backup: &Path,
        tree_path: &Path,
        password: Option<&str>,
    ) -> Result<(), StoreError> {
        verify_file_with(backup, password)?;
        if tree_path.exists() {
            std::fs::create_dir_all(&self.dir)?;
            let now = crate::edit::now_iso();
            let aside = self.dir.join(format!(
                "{} {} {} {}.ancestry",
                self.stem,
                tr!("backup.before_restore"),
                &now[..10],
                now[11..19].replace(':', "-")
            ));
            std::fs::copy(tree_path, aside)?;
        }
        write_atomic(tree_path, |tmp| {
            std::fs::copy(backup, tmp)?;
            verify_file_with(tmp, password)
        })
    }

    /// Po změně hesla rodokmenu převede i jeho zálohy na nové heslo, aby
    /// v zálohách nezůstala nechráněná data. Každá záloha se přepíše atomicky;
    /// zálohu, kterou staré heslo neotevře (ještě starší heslo), nechá být.
    /// Vrací počet převedených záloh.
    pub fn change_password(
        &self,
        old: Option<&str>,
        new: Option<&str>,
    ) -> Result<usize, StoreError> {
        let mut changed = 0;
        let entries: Vec<PathBuf> = std::fs::read_dir(&self.dir)
            .into_iter()
            .flatten()
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.extension().is_some_and(|e| e == "ancestry"))
            .collect();
        for path in entries {
            let encrypted = is_encrypted(&path);
            let current = if encrypted { old } else { None };
            if encrypted == new.is_some() && current == new {
                continue;
            }
            if verify_file_with(&path, current).is_err() {
                continue;
            }
            write_atomic(&path, |tmp| {
                // ATTACH převezme režim spojení, proto ne jen pro čtení
                let conn = Connection::open(&path)?;
                if let Some(pw) = current {
                    apply_key(&conn, pw)?;
                }
                export_conn(&conn, tmp, new, encrypted)?;
                drop(conn);
                verify_file_with(tmp, new)
            })?;
            changed += 1;
        }
        Ok(changed)
    }
}

#[cfg(test)]
mod password_crash_tests {
    //! Pád uprostřed nastavení nebo změny hesla: původní soubor musí zůstat
    //! nezměněný a čitelný původním heslem.
    use super::*;
    use crate::model::{Name, NameKind, Sex};

    fn dir(name: &str) -> PathBuf {
        let d =
            std::env::temp_dir().join(format!("ancestry-pwcrash-{name}-{}", std::process::id()));
        std::fs::remove_dir_all(&d).ok();
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    fn sample(path: &Path) -> Store {
        let mut s = Store::open(path).unwrap();
        let name = Name {
            given: "Jarmila".into(),
            surname: "Pádová".into(),
            kind: NameKind::Primary,
            ..Default::default()
        };
        s.add_person(Sex::Female, &[name], true).unwrap();
        s
    }

    fn count(path: &Path, pw: Option<&str>) -> usize {
        Store::open_with_password(path, pw)
            .unwrap()
            .person_ids()
            .unwrap()
            .len()
    }

    #[test]
    fn crash_after_copy_before_replace_keeps_original() {
        for (old, new) in [
            (None, Some("nové")),
            (Some("staré"), Some("nové")),
            (Some("staré"), None),
        ] {
            let d = dir("prepared");
            let path = d.join("r.ancestry");
            let mut store = sample(&path);
            if old.is_some() {
                store.set_password(Some(&path), old).unwrap();
            }
            let before = std::fs::read(&path).unwrap();
            let tmp = store.prepare_password_change(&path, new).unwrap();
            // „pád“: program skončí před nahrazením souboru
            drop(store);
            assert_eq!(
                std::fs::read(&path).unwrap(),
                before,
                "původní soubor se nesmí změnit"
            );
            assert_eq!(count(&path, old), 1);
            verify_file_with(&path, old).unwrap();
            // připravená kopie je úplná s novým heslem, jen nebyla použita
            verify_file_with(&tmp, new).unwrap();
            std::fs::remove_dir_all(&d).ok();
        }
    }

    #[test]
    fn crash_while_writing_copy_keeps_original() {
        let d = dir("partial");
        let path = d.join("r.ancestry");
        let mut store = sample(&path);
        store.set_password(Some(&path), Some("staré")).unwrap();
        let tmp = store.prepare_password_change(&path, Some("nové")).unwrap();
        // „pád“ uprostřed zápisu kopie: zbude jen její začátek
        let bytes = std::fs::read(&tmp).unwrap();
        std::fs::write(&tmp, &bytes[..bytes.len() / 2]).unwrap();
        drop(store);
        assert_eq!(count(&path, Some("staré")), 1);
        assert!(verify_file_with(&tmp, Some("nové")).is_err());
        std::fs::remove_dir_all(&d).ok();
    }

    #[test]
    fn failed_copy_leaves_original_and_no_temp() {
        let d = dir("failed");
        let path = d.join("r.ancestry");
        let mut store = sample(&path);
        store.set_password(Some(&path), Some("staré")).unwrap();
        // cíl ve složce, která neexistuje: zápis kopie selže
        let missing = d.join("neni").join("r.ancestry");
        assert!(
            store
                .prepare_password_change(&missing, Some("nové"))
                .is_err()
        );
        // rodokmen dál funguje se starým heslem
        assert_eq!(store.person_ids().unwrap().len(), 1);
        drop(store);
        assert_eq!(count(&path, Some("staré")), 1);
        let leftovers = std::fs::read_dir(&d).unwrap().count();
        assert_eq!(leftovers, 1, "žádné dočasné soubory");
        std::fs::remove_dir_all(&d).ok();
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

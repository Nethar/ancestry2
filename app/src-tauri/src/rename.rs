//! Dočasný převod dat po změně identifikátoru (`cz.nethar.ancestry` → `cz.nethar.atavia`).
//!
//! Verze se starým identifikátorem uložila nastavení z localStorage do souboru
//! `nastaveni-z-ancestry.json` ve složce dat nového identifikátoru. Tady se převezmou
//! zálohy a poloha okna ze staré složky a nastavení se předá rozhraní.
//! Až všichni uživatelé přejdou na novou verzi, modul se smaže.

use std::path::Path;
use tauri::Manager;

const OLD_IDENTIFIER: &str = "cz.nethar.ancestry";
const SETTINGS_FILE: &str = "nastaveni-z-ancestry.json";

/// Přesune zálohy a uloženou polohu okna ze složek starého identifikátoru, pokud
/// v nových ještě nejsou. Chyba převodu nesmí zastavit spuštění.
pub fn migrate_files(app: &tauri::AppHandle) {
    let path = app.path();
    if let (Ok(data), Ok(new_data)) = (path.data_dir(), path.app_data_dir()) {
        move_if_missing(
            &data.join(OLD_IDENTIFIER).join("Zálohy"),
            &new_data.join("Zálohy"),
        );
    }
    if let (Ok(config), Ok(new_config)) = (path.config_dir(), path.app_config_dir()) {
        let name = ".window-state.json";
        move_if_missing(
            &config.join(OLD_IDENTIFIER).join(name),
            &new_config.join(name),
        );
    }
}

fn move_if_missing(old: &Path, new: &Path) {
    if !old.exists() || new.exists() {
        return;
    }
    if let Some(parent) = new.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    if std::fs::rename(old, new).is_err() {
        // jiný disk: zkopírovat, starý zůstane
        let _ = copy_recursive(old, new);
    }
}

fn copy_recursive(from: &Path, to: &Path) -> std::io::Result<()> {
    if from.is_dir() {
        std::fs::create_dir_all(to)?;
        for entry in std::fs::read_dir(from)? {
            let entry = entry?;
            copy_recursive(&entry.path(), &to.join(entry.file_name()))?;
        }
        Ok(())
    } else {
        std::fs::copy(from, to).map(|_| ())
    }
}

/// Vrátí nastavení uložené verzí se starým identifikátorem (JSON klíč → hodnota)
/// a soubor smaže, takže se převezme jen jednou.
#[tauri::command]
pub fn rename_bridge_take(app: tauri::AppHandle) -> Option<String> {
    let file = app.path().app_data_dir().ok()?.join(SETTINGS_FILE);
    let text = std::fs::read_to_string(&file).ok()?;
    let _ = std::fs::remove_file(&file);
    Some(text)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn moves_backups_once() {
        let dir = std::env::temp_dir().join(format!("atavia-rename-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let old = dir.join("old").join("Zálohy");
        std::fs::create_dir_all(old.join("Rod")).unwrap();
        std::fs::write(old.join("Rod").join("a.atavia"), b"x").unwrap();
        let new = dir.join("new").join("Zálohy");
        move_if_missing(&old, &new);
        assert!(new.join("Rod").join("a.atavia").exists());
        assert!(!old.exists());
        // nová složka už existuje: nic se nepřepíše
        std::fs::create_dir_all(&old).unwrap();
        std::fs::write(old.join("b"), b"y").unwrap();
        move_if_missing(&old, &new);
        assert!(!new.join("b").exists());
        let _ = std::fs::remove_dir_all(&dir);
    }
}

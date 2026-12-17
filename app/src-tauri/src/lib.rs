use std::path::PathBuf;
use std::sync::Mutex;

use ancestry_core::legacy::LegacyError;
use ancestry_core::{ImportError, ImportReport, PersonSummary, Store, TreeStats};
use serde::Serialize;
use tauri::State;

/// Otevřený rodokmen. Převedený starý rodokmen je jen v paměti, dokud se neuloží.
#[derive(Default)]
struct AppState {
    tree: Mutex<Option<OpenTree>>,
}

struct OpenTree {
    store: Store,
    /// Soubor `.ancestry`, do kterého se ukládá (u převedeného rodokmenu zatím žádný).
    path: Option<PathBuf>,
}

#[derive(Serialize)]
struct AppInfo {
    app_version: &'static str,
    core_version: &'static str,
    file_extension: &'static str,
}

/// Základní informace o programu pro okno „O programu“.
#[tauri::command]
fn app_info() -> AppInfo {
    AppInfo {
        app_version: env!("CARGO_PKG_VERSION"),
        core_version: ancestry_core::VERSION,
        file_extension: ancestry_core::FILE_EXTENSION,
    }
}

/// Chyba pro uživatelské rozhraní: `code` umožní reagovat (např. vyžádat heslo).
#[derive(Serialize)]
struct UiError {
    code: &'static str,
    message: String,
}

impl From<ImportError> for UiError {
    fn from(e: ImportError) -> Self {
        let code = match &e {
            ImportError::Legacy(LegacyError::PasswordRequired) => "password_required",
            ImportError::Legacy(LegacyError::WrongPassword) => "wrong_password",
            _ => "error",
        };
        UiError {
            code,
            message: e.to_string(),
        }
    }
}

impl From<ancestry_core::StoreError> for UiError {
    fn from(e: ancestry_core::StoreError) -> Self {
        UiError {
            code: "error",
            message: e.to_string(),
        }
    }
}

#[derive(Serialize)]
struct TreeOverview {
    name: String,
    path: Option<String>,
    /// Rodokmen byl převeden ze staré verze a ještě není uložený.
    unsaved_import: bool,
    stats: TreeStats,
    report: Option<ImportReport>,
    people: Vec<PersonSummary>,
    active_person: Option<i64>,
}

fn overview(tree: &OpenTree, report: Option<ImportReport>) -> Result<TreeOverview, UiError> {
    let store = &tree.store;
    let file_name = tree
        .path
        .as_ref()
        .and_then(|p| p.file_stem())
        .map(|s| s.to_string_lossy().into_owned());
    Ok(TreeOverview {
        name: store
            .meta("name")?
            .or(file_name)
            .unwrap_or_else(|| "Bez názvu".into()),
        path: tree.path.as_ref().map(|p| p.to_string_lossy().into_owned()),
        unsaved_import: tree.path.is_none(),
        stats: store.stats()?,
        report,
        people: store.person_summaries()?,
        active_person: store.meta("active_person")?.and_then(|s| s.parse().ok()),
    })
}

/// Otevře rodokmen: nový formát `.ancestry` přímo, starý (`.rod`, `.rodz`, `.rodx`) převodem.
#[tauri::command]
fn open_tree(
    path: String,
    password: Option<String>,
    state: State<AppState>,
) -> Result<TreeOverview, UiError> {
    let path = PathBuf::from(path);
    let is_new = path
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case(ancestry_core::FILE_EXTENSION));
    let (tree, report) = if is_new {
        (
            OpenTree {
                store: Store::open(&path)?,
                path: Some(path),
            },
            None,
        )
    } else {
        let (store, report) = ancestry_core::import_legacy_file(&path, password.as_deref())?;
        (OpenTree { store, path: None }, Some(report))
    };
    let result = overview(&tree, report)?;
    *state.tree.lock().expect("zámek stavu") = Some(tree);
    Ok(result)
}

/// Uloží otevřený rodokmen do nového souboru `.ancestry` a dál pracuje s ním.
#[tauri::command]
fn save_tree_as(path: String, state: State<AppState>) -> Result<TreeOverview, UiError> {
    let mut path = PathBuf::from(path);
    if path.extension().is_none() {
        path.set_extension(ancestry_core::FILE_EXTENSION);
    }
    let mut guard = state.tree.lock().expect("zámek stavu");
    let current = guard.as_ref().ok_or(UiError {
        code: "error",
        message: "Není otevřený žádný rodokmen.".into(),
    })?;
    current.store.save_as(&path)?;
    let tree = OpenTree {
        store: Store::open(&path)?,
        path: Some(path),
    };
    let result = overview(&tree, None)?;
    *guard = Some(tree);
    Ok(result)
}

#[tauri::command]
fn close_tree(state: State<AppState>) {
    *state.tree.lock().expect("zámek stavu") = None;
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .manage(AppState::default())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![
            app_info,
            open_tree,
            save_tree_as,
            close_tree
        ])
        .run(tauri::generate_context!())
        .expect("chyba při spuštění aplikace");
}

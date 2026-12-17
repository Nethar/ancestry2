use std::path::PathBuf;
use std::sync::Mutex;

use ancestry_core::legacy::LegacyError;
use ancestry_core::{
    EventData, HistoryState, ImportError, ImportReport, PersonCard, PersonData, PersonSummary,
    Relative, RelativeSource, Store, TreeGraph, TreeOptions, TreeStats, UnionKind, Warning,
};
use serde::Serialize;
use tauri::http::{Response, StatusCode};
use tauri::{Manager, State};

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
    app_version: String,
    core_version: &'static str,
    file_extension: &'static str,
}

/// Základní informace o programu pro okno „O programu“.
#[tauri::command]
fn app_info(app: tauri::AppHandle) -> AppInfo {
    AppInfo {
        // Verze z tauri.conf.json (testovací buildy mají číslo buildu navíc).
        app_version: app.package_info().version.to_string(),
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
    history: HistoryState,
    /// Názvy uživatelských polí custom1–custom5 (prázdné, pokud nejsou pojmenovaná).
    custom_labels: Vec<String>,
    /// Místa pro nabídku při psaní.
    places: Vec<String>,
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
        history: store.history_state(),
        custom_labels: (1..=5)
            .map(|i| {
                store
                    .meta(&format!("custom{i}_label"))
                    .map(Option::unwrap_or_default)
            })
            .collect::<Result<_, _>>()?,
        places: store.place_names()?,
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
    let current = guard.as_mut().ok_or_else(no_tree)?;
    current.store.save_as(&path)?;
    let mut store = Store::open(&path)?;
    store.take_history_from(&mut current.store);
    let tree = OpenTree {
        store,
        path: Some(path),
    };
    let result = overview(&tree, None)?;
    *guard = Some(tree);
    Ok(result)
}

/// Karta osoby: údaje, události, rodiče, sourozenci, partneři, děti a média.
#[tauri::command]
fn person_card(id: i64, state: State<AppState>) -> Result<Option<PersonCard>, UiError> {
    let guard = state.tree.lock().expect("zámek stavu");
    let Some(tree) = guard.as_ref() else {
        return Ok(None);
    };
    let card = tree.store.person_card(id)?;
    if card.is_some() && tree.path.is_some() {
        // Zapamatuje si naposledy zobrazenou osobu, aby se příště otevřela znovu.
        tree.store.set_meta("active_person", &id.to_string())?;
    }
    Ok(card)
}

fn mime_type(file_type: &str) -> &'static str {
    match file_type.to_ascii_lowercase().trim_start_matches('.') {
        "jpg" | "jpeg" => "image/jpeg",
        "png" => "image/png",
        "gif" => "image/gif",
        "bmp" => "image/bmp",
        "webp" => "image/webp",
        "tif" | "tiff" => "image/tiff",
        "svg" => "image/svg+xml",
        "pdf" => "application/pdf",
        "txt" => "text/plain; charset=utf-8",
        "htm" | "html" => "text/html; charset=utf-8",
        _ => "application/octet-stream",
    }
}

/// Obsah fotky, dokumentu nebo portrétu pro adresu `media://localhost/<id>`.
fn media_response(app: &tauri::AppHandle, path: &str) -> Response<Vec<u8>> {
    let not_found = || {
        Response::builder()
            .status(StatusCode::NOT_FOUND)
            .body(Vec::new())
            .expect("odpověď")
    };
    let Ok(id) = path.trim_matches('/').parse::<i64>() else {
        return not_found();
    };
    let state = app.state::<AppState>();
    let guard = state.tree.lock().expect("zámek stavu");
    let Some(tree) = guard.as_ref() else {
        return not_found();
    };
    let (file_type, data) = match tree.store.media_content(id) {
        Ok(Some(c)) => (c.file_type, c.data),
        _ => match tree.store.media_linked_path(id) {
            Ok(Some(linked)) => match std::fs::read(&linked) {
                Ok(data) => {
                    let ext = std::path::Path::new(&linked)
                        .extension()
                        .map(|e| e.to_string_lossy().into_owned())
                        .unwrap_or_default();
                    (ext, data)
                }
                Err(_) => return not_found(),
            },
            _ => return not_found(),
        },
    };
    Response::builder()
        .header("Content-Type", mime_type(&file_type))
        .header("Cache-Control", "no-store")
        .body(data)
        .expect("odpověď")
}

/// Výsledek úpravy: nové údaje pro seznam osob a stav historie.
#[derive(Serialize)]
struct Edited<T> {
    value: T,
    people: Vec<PersonSummary>,
    stats: TreeStats,
    history: HistoryState,
    places: Vec<String>,
}

fn no_tree() -> UiError {
    UiError {
        code: "error",
        message: "Není otevřený žádný rodokmen.".into(),
    }
}

/// Provede úpravu otevřeného rodokmenu.
fn mutate<T>(
    state: &State<AppState>,
    f: impl FnOnce(&mut Store) -> Result<T, ancestry_core::StoreError>,
) -> Result<Edited<T>, UiError> {
    let mut guard = state.tree.lock().expect("zámek stavu");
    let tree = guard.as_mut().ok_or_else(no_tree)?;
    let value = f(&mut tree.store)?;
    Ok(Edited {
        value,
        people: tree.store.person_summaries()?,
        stats: tree.store.stats()?,
        history: tree.store.history_state(),
        places: tree.store.place_names()?,
    })
}

/// Založí nový prázdný rodokmen (v paměti, dokud se neuloží).
#[tauri::command]
fn new_tree(state: State<AppState>) -> Result<TreeOverview, UiError> {
    let tree = OpenTree {
        store: Store::in_memory()?,
        path: None,
    };
    let result = overview(&tree, None)?;
    *state.tree.lock().expect("zámek stavu") = Some(tree);
    Ok(result)
}

#[tauri::command]
fn create_person(data: PersonData, state: State<AppState>) -> Result<Edited<i64>, UiError> {
    mutate(&state, |s| s.create_person(&data))
}

#[tauri::command]
fn update_person(id: i64, data: PersonData, state: State<AppState>) -> Result<Edited<()>, UiError> {
    mutate(&state, |s| s.update_person(id, &data))
}

#[tauri::command]
fn delete_person(id: i64, state: State<AppState>) -> Result<Edited<()>, UiError> {
    mutate(&state, |s| s.delete_person(id))
}

#[tauri::command]
fn add_relative(
    anchor: i64,
    relative: Relative,
    source: RelativeSource,
    state: State<AppState>,
) -> Result<Edited<i64>, UiError> {
    mutate(&state, |s| s.add_relative(anchor, relative, &source))
}

#[tauri::command]
fn remove_child(family: i64, child: i64, state: State<AppState>) -> Result<Edited<()>, UiError> {
    mutate(&state, |s| s.remove_child(family, child))
}

#[tauri::command]
fn remove_partner(family: i64, person: i64, state: State<AppState>) -> Result<Edited<()>, UiError> {
    mutate(&state, |s| s.remove_partner(family, person))
}

#[tauri::command]
fn update_family(
    family: i64,
    kind: String,
    events: Vec<EventData>,
    state: State<AppState>,
) -> Result<Edited<()>, UiError> {
    mutate(&state, |s| {
        s.update_family(family, UnionKind::from_code(&kind), &events)
    })
}

#[tauri::command]
fn set_tree_name(name: String, state: State<AppState>) -> Result<Edited<()>, UiError> {
    mutate(&state, |s| s.set_tree_name(&name))
}

/// Výřez rodokmenu pro strom: předci a potomci osoby.
#[tauri::command]
fn tree_graph(
    root: i64,
    up: u32,
    down: u32,
    options: TreeOptions,
    state: State<AppState>,
) -> Result<Option<TreeGraph>, UiError> {
    let guard = state.tree.lock().expect("zámek stavu");
    let tree = guard.as_ref().ok_or_else(no_tree)?;
    Ok(tree
        .store
        .tree_graph(root, up.min(30), down.min(30), &options)?)
}

/// Upozornění k údajům osoby ve formuláři (data a časové rozpory).
#[tauri::command]
fn check_person(
    id: Option<i64>,
    data: PersonData,
    anchor: Option<i64>,
    relative: Option<Relative>,
    state: State<AppState>,
) -> Result<Vec<Warning>, UiError> {
    let guard = state.tree.lock().expect("zámek stavu");
    let tree = guard.as_ref().ok_or_else(no_tree)?;
    Ok(tree.store.check_person(id, &data, anchor.zip(relative))?)
}

#[tauri::command]
fn check_family(
    family: i64,
    events: Vec<EventData>,
    state: State<AppState>,
) -> Result<Vec<Warning>, UiError> {
    let guard = state.tree.lock().expect("zámek stavu");
    let tree = guard.as_ref().ok_or_else(no_tree)?;
    Ok(tree.store.check_family(family, &events)?)
}

/// Zpět. Vrací popis vráceného kroku.
#[tauri::command]
fn undo(state: State<AppState>) -> Result<Edited<Option<String>>, UiError> {
    mutate(&state, |s| s.undo())
}

#[tauri::command]
fn redo(state: State<AppState>) -> Result<Edited<Option<String>>, UiError> {
    mutate(&state, |s| s.redo())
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
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_process::init())
        .register_uri_scheme_protocol("media", |ctx, request| {
            media_response(ctx.app_handle(), request.uri().path())
        })
        .invoke_handler(tauri::generate_handler![
            app_info,
            open_tree,
            save_tree_as,
            person_card,
            new_tree,
            create_person,
            update_person,
            delete_person,
            add_relative,
            remove_child,
            remove_partner,
            update_family,
            set_tree_name,
            check_person,
            check_family,
            tree_graph,
            undo,
            redo,
            close_tree
        ])
        .run(tauri::generate_context!())
        .expect("chyba při spuštění aplikace");
}

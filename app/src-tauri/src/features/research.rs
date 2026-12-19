//! Pátrání po předcích: kde hledat osobu online (jádro: `atavia_core::research`).

use atavia_core::research::OnlineSearch;
use tauri::State;

use crate::{AppState, UiError, read_tree};

/// Archiv s matrikami a odkazy s vyplněným hledáním pro osobu.
#[tauri::command]
pub(crate) fn online_search(
    person: i64,
    state: State<AppState>,
) -> Result<Option<OnlineSearch>, UiError> {
    read_tree(&state, |s| s.online_search(person))
}

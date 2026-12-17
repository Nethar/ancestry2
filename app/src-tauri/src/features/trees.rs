//! Další druhy stromů a úpravy zobrazení.

use tauri::State;

use crate::{AppState, UiError, read_tree};

/// Strom „Rodina“: jeden svazek osoby s rodiči obou partnerů a dětmi.
#[tauri::command]
pub fn family_tree(
    person: i64,
    family: Option<i64>,
    state: State<AppState>,
) -> Result<Option<ancestry_core::FamilyTree>, UiError> {
    read_tree(&state, |s| s.family_tree(person, family))
}

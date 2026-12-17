//! Karta osoby a ovládání: názvy vlastních údajů.

use tauri::State;

use crate::{AppState, Edited, UiError, mutate};

/// Pojmenuje vlastní údaj 1–5 (prázdný název pojmenování zruší).
#[tauri::command]
pub(crate) fn set_custom_label(
    index: usize,
    label: String,
    state: State<AppState>,
) -> Result<Edited<Vec<String>>, UiError> {
    mutate(&state, |s| {
        s.set_custom_label(index, &label)?;
        s.custom_labels()
    })
}

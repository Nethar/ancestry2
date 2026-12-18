//! Časová osa: životy osob na ose let.

use atavia_core::timeline::TimelineData;
use tauri::State;

use crate::{AppState, UiError, read_tree};

/// Podklady časové osy vybraných osob (`None` = celý rodokmen).
#[tauri::command]
pub(crate) fn timeline_data(
    persons: Option<Vec<i64>>,
    state: State<AppState>,
) -> Result<TimelineData, UiError> {
    read_tree(&state, |s| s.timeline(persons.as_deref()))
}

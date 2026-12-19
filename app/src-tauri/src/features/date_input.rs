//! Pole data: nápověda pod polem (jak program datum pochopil, štítky upřesnění).

use atavia_core::calendar::date_hint::{DateHint, date_hint as hint};

/// Rozebere text pole data pro nápovědu pod polem.
#[tauri::command]
pub fn date_hint(text: String) -> DateHint {
    hint(&text)
}

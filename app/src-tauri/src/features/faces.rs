//! Obličeje osob na fotkách (jádro: `atavia_core::media::faces`).

use atavia_core::media::faces::{FaceRect, FaceTag};
use tauri::State;

use crate::{AppState, Edited, UiError, mutate, read_tree};

/// Označené obličeje na fotce.
#[tauri::command]
pub(crate) fn media_faces(media: i64, state: State<AppState>) -> Result<Vec<FaceTag>, UiError> {
    read_tree(&state, |s| s.media_faces(media))
}

/// Označí obličej osoby na fotce (`rect` = `None` označení zruší).
#[tauri::command]
pub(crate) fn media_set_face(
    media: i64,
    person: i64,
    rect: Option<FaceRect>,
    state: State<AppState>,
) -> Result<Edited<()>, UiError> {
    mutate(&state, |s| s.set_media_face(media, person, rect))
}

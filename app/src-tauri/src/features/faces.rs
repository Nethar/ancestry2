//! Obličeje osob na fotkách (jádro: `atavia_core::media::faces`).

use atavia_core::media::face_detect::{DetectedFace, detect_faces};
use atavia_core::media::faces::{FaceRect, FaceTag};
use tauri::State;
use tauri::ipc::{InvokeBody, Request};

use crate::{AppState, Edited, UiError, mutate, read_tree, ui_error};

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

/// Návrhy obličejů v obrázku: tělo požadavku jsou body RGBA (okno obrázek načte
/// a zmenší), rozměry jsou v hlavičkách `width` a `height`. Počítá se mimo hlavní vlákno.
#[tauri::command]
pub(crate) async fn media_detect_faces(request: Request<'_>) -> Result<Vec<DetectedFace>, UiError> {
    let size = |name: &str| -> Result<u32, UiError> {
        request
            .headers()
            .get(name)
            .and_then(|v| v.to_str().ok())
            .and_then(|v| v.parse().ok())
            .ok_or_else(|| ui_error(format!("chybí {name}")))
    };
    let (width, height) = (size("width")?, size("height")?);
    let rgba = match request.body() {
        InvokeBody::Raw(data) => data.clone(),
        InvokeBody::Json(_) => return Err(ui_error("chybí obrázek")),
    };
    tauri::async_runtime::spawn_blocking(move || detect_faces(&rgba, width, height))
        .await
        .map_err(|e| ui_error(e.to_string()))?
        .map_err(|e| ui_error(e.to_string()))
}

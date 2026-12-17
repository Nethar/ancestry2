//! Místa: Správa míst (údaje, další názvy, sloučení variant, mazání) a mapa.

use ancestry_core::places::{PlaceData, PlaceInfo, PlaceUse};
use tauri::State;

use crate::{AppState, Edited, UiError, mutate, read_tree};

/// Všechna místa rodokmenu s údaji a počtem použití.
#[tauri::command]
pub(crate) fn places_overview(state: State<AppState>) -> Result<Vec<PlaceInfo>, UiError> {
    read_tree(&state, |s| s.places_overview())
}

/// Osoby a události, u kterých je místo.
#[tauri::command]
pub(crate) fn place_uses(place: i64, state: State<AppState>) -> Result<Vec<PlaceUse>, UiError> {
    read_tree(&state, |s| s.place_uses(place))
}

/// Skupiny pravděpodobných variant téhož místa.
#[tauri::command]
pub(crate) fn place_variants(state: State<AppState>) -> Result<Vec<Vec<i64>>, UiError> {
    read_tree(&state, |s| s.place_variants())
}

/// Uloží údaje místa; vrátí nový přehled míst.
#[tauri::command]
pub(crate) fn place_update(
    id: i64,
    data: PlaceData,
    state: State<AppState>,
) -> Result<Edited<Vec<PlaceInfo>>, UiError> {
    mutate(&state, |s| {
        s.update_place(id, &data)?;
        s.places_overview()
    })
}

/// Založí místo bez události (např. nadřazený kraj).
#[tauri::command]
pub(crate) fn place_add(
    data: PlaceData,
    state: State<AppState>,
) -> Result<Edited<Vec<PlaceInfo>>, UiError> {
    mutate(&state, |s| {
        s.add_place(&data)?;
        s.places_overview()
    })
}

/// Sloučí varianty do jednoho místa.
#[tauri::command]
pub(crate) fn place_merge(
    target: i64,
    others: Vec<i64>,
    state: State<AppState>,
) -> Result<Edited<Vec<PlaceInfo>>, UiError> {
    mutate(&state, |s| {
        s.merge_places(target, &others)?;
        s.places_overview()
    })
}

/// Smaže nepoužité místo.
#[tauri::command]
pub(crate) fn place_delete(
    id: i64,
    state: State<AppState>,
) -> Result<Edited<Vec<PlaceInfo>>, UiError> {
    mutate(&state, |s| {
        s.delete_place(id)?;
        s.places_overview()
    })
}

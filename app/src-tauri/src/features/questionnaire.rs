//! Dotazník pro příbuzné (jádro: `atavia_core::questionnaire`). Stránku dotazníku
//! sestaví rozhraní z údajů, které vrátí `questionnaire_data`.

use std::path::Path;

use atavia_core::questionnaire::answers::{self, Answers, Review};
use atavia_core::questionnaire::{Questionnaire, Scope};
use serde::Serialize;
use tauri::State;

use crate::{AppState, Edited, UiError, mutate, read_tree, ui_error};

/// Údaje dotazníku pro osobu a okruh příbuzných.
#[tauri::command]
pub(crate) fn questionnaire_data(
    person: i64,
    scope: Scope,
    state: State<AppState>,
) -> Result<Questionnaire, UiError> {
    read_tree(&state, |s| s.questionnaire(person, scope))
}

/// Uloží hotovou stránku dotazníku.
#[tauri::command]
pub(crate) fn questionnaire_save(path: String, html: String) -> Result<(), UiError> {
    atavia_core::safety::write_bytes_atomic(Path::new(&path), html.as_bytes())
        .map_err(|e| ui_error(atavia_core::tr!("app.save_failed", detail = e)))
}

/// Přečtené odpovědi a přehled navržených změn.
#[derive(Serialize)]
pub(crate) struct AnswersReview {
    answers: Answers,
    review: Review,
}

/// Přečte odpovědi z vloženého textu, nebo (je-li `path`) ze souboru.
#[tauri::command]
pub(crate) fn answers_review(
    text: Option<String>,
    path: Option<String>,
    state: State<AppState>,
) -> Result<AnswersReview, UiError> {
    let text = match path {
        Some(p) => {
            let data = std::fs::read(&p).map_err(|e| ui_error(e.to_string()))?;
            String::from_utf8_lossy(&data).into_owned()
        }
        None => text.unwrap_or_default(),
    };
    let answers = answers::parse(&text).map_err(|e| ui_error(e.to_string()))?;
    let review = read_tree(&state, |s| s.answers_review(&answers))?;
    Ok(AnswersReview { answers, review })
}

/// Zapíše vybrané změny jedním krokem. Vrací počet zapsaných změn.
#[tauri::command]
pub(crate) fn answers_apply(
    answers: Answers,
    accepted: Vec<String>,
    date: String,
    state: State<AppState>,
) -> Result<Edited<usize>, UiError> {
    mutate(&state, |s| s.apply_answers(&answers, &accepted, &date))
}

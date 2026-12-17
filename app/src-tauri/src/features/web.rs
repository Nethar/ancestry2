//! Export rodokmenu jako webové stránky a tabulky.

use std::path::Path;

use ancestry_core::web::{self, ColumnInfo, Delimiter, Table, TableOptions};
use serde::{Deserialize, Serialize};
use tauri::State;

use crate::{AppState, UiError, read_tree, ui_error};

fn write_file(path: &str, data: &[u8]) -> Result<(), UiError> {
    ancestry_core::safety::write_bytes_atomic(Path::new(path), data)
        .map_err(|e| ui_error(format!("Soubor se nepodařilo uložit: {e}")))
}

/// Skupiny rodokmenu pro výběr exportovaných osob.
#[tauri::command]
pub fn export_groups(state: State<AppState>) -> Result<Vec<String>, UiError> {
    read_tree(&state, web::group_names)
}

/// Sloupce, které lze dát do tabulky.
#[tauri::command]
pub fn table_export_columns(state: State<AppState>) -> Result<Vec<ColumnInfo>, UiError> {
    read_tree(&state, web::columns)
}

#[derive(Serialize)]
pub struct TablePreview {
    table: Table,
    /// Počet všech vybraných osob (náhled ukazuje jen začátek).
    total: usize,
}

/// Náhled tabulky: prvních několik řádků a počet osob.
#[tauri::command]
pub fn table_export_preview(
    options: TableOptions,
    state: State<AppState>,
) -> Result<TablePreview, UiError> {
    read_tree(&state, |s| {
        let full = web::build_table(s, &options, None)?;
        let total = full.rows.len();
        Ok(TablePreview {
            table: Table {
                header: full.header,
                rows: full.rows.into_iter().take(30).collect(),
            },
            total,
        })
    })
}

#[derive(Deserialize, Clone, Copy)]
#[serde(rename_all = "snake_case")]
pub enum TableFormat {
    Csv,
    Xlsx,
}

/// Uloží tabulku jako CSV nebo XLSX. Vrací počet osob.
#[tauri::command]
pub fn table_export_save(
    options: TableOptions,
    format: TableFormat,
    delimiter: Option<Delimiter>,
    sheet_name: Option<String>,
    path: String,
    state: State<AppState>,
) -> Result<usize, UiError> {
    let table = read_tree(&state, |s| web::build_table(s, &options, None))?;
    let data = match format {
        TableFormat::Csv => table.to_csv(delimiter.unwrap_or_default(), options.header),
        TableFormat::Xlsx => table
            .to_xlsx(options.header, sheet_name.as_deref().unwrap_or("Osoby"))
            .map_err(|e| ui_error(format!("Tabulku se nepodařilo vytvořit: {e}")))?,
    };
    write_file(&path, &data)?;
    Ok(table.rows.len())
}

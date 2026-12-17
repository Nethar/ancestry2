//! Export rodokmenu jako webové stránky a tabulky (CSV, XLSX).

pub mod data;
pub mod table;
mod xlsx;

pub use data::{Selection, group_names};
pub use table::{Column, ColumnInfo, Delimiter, Table, TableOptions, build_table, columns};

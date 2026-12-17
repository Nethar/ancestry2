//! Jádro programu Ancestry 2.
//!
//! Neví nic o uživatelském rozhraní. Obsahuje datový model rodokmenu,
//! práci se souborem `.ancestry` (SQLite) a později importy a exporty
//! (staré `.rod`/`.rodz`, GEDCOM) a generování PDF.

pub mod date;
pub mod model;
pub mod store;

pub use date::{DateQualifier, GenDate};
pub use model::*;
pub use store::{Store, StoreError};

/// Verze jádra (shodná s verzí workspace).
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Přípona nového formátu souboru.
pub const FILE_EXTENSION: &str = "ancestry";

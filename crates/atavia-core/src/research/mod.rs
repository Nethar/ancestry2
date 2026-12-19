//! Pomůcky k dalšímu pátrání po předcích: kde hledat osobu online (matriky
//! archivů, rodopisné servery) a později přehled toho, co v rodokmenu chybí.

pub mod online;

pub use online::{Archive, OnlineLink, OnlineSearch};

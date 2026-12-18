//! Podpořte Ancestry: údaje pro dobrovolný příspěvek (QR platba).

use ancestry_core::support::{self, Payment};

/// Platba na účet autora s volitelnou částkou v Kč (`None`, není-li účet vyplněný).
#[tauri::command]
pub fn support_payment(amount: Option<u32>) -> Option<Payment> {
    support::payment(amount)
}

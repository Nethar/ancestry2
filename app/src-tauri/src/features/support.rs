//! Podpořte Ancestry: údaje pro dobrovolný příspěvek (QR platba).

use ancestry_core::support::{self, Currency, Payment};

/// Platba na účet autora v korunách nebo eurech s volitelnou částkou.
#[tauri::command]
pub fn support_payment(currency: Currency, amount: Option<u32>) -> Option<Payment> {
    support::payment(currency, amount)
}

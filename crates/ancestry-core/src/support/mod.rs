//! Podpořte Ancestry: platba QR kódem (formát Short Payment Descriptor, „QR Platba“
//! českých bank) na účet autora, převod čísla účtu na IBAN.

use qrcode::render::svg;
use qrcode::{EcLevel, QrCode};
use serde::Serialize;

/// Účet autora pro dobrovolné příspěvky (předčíslí-číslo/kód banky).
/// Prázdný = okno ukáže jen text bez QR platby.
pub const ACCOUNT: &str = "2100027066/2010";

/// Zpráva pro příjemce v QR platbě (bez diakritiky, kterou některé banky nezobrazí).
pub const PAYMENT_MESSAGE: &str = "Ancestry 2 - dobrovolny prispevek";

/// Údaje pro platbu zobrazené v okně.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Payment {
    /// Číslo účtu v českém tvaru, např. `19-2000145399/0800`.
    pub account: String,
    /// IBAN po čtveřicích, např. `CZ65 0800 …`.
    pub iban: String,
    /// BIC banky, je-li známý.
    pub bic: Option<String>,
    /// QR kód platby jako SVG.
    pub qr_svg: String,
}

/// Chyba v čísle účtu.
#[derive(Debug, Clone, PartialEq, thiserror::Error)]
pub enum AccountError {
    #[error("číslo účtu nemá tvar předčíslí-číslo/kód banky")]
    Format,
    #[error("číslo účtu neprošlo kontrolou modulo 11")]
    Checksum,
}

/// Převede české číslo účtu (`[předčíslí-]číslo/kód`) na IBAN bez mezer.
pub fn czech_iban(account: &str) -> Result<String, AccountError> {
    let account: String = account.chars().filter(|c| !c.is_whitespace()).collect();
    let (left, bank) = account.split_once('/').ok_or(AccountError::Format)?;
    let (prefix, number) = left.split_once('-').unwrap_or(("", left));
    let digits = |s: &str, max: usize| {
        !s.is_empty() && s.len() <= max && s.bytes().all(|b| b.is_ascii_digit())
    };
    if !(prefix.is_empty() || digits(prefix, 6))
        || !digits(number, 10)
        || bank.len() != 4
        || !digits(bank, 4)
    {
        return Err(AccountError::Format);
    }
    let prefix = format!("{prefix:0>6}");
    let number = format!("{number:0>10}");
    if !mod11(&prefix, &[10, 5, 8, 4, 2, 1]) || !mod11(&number, &[6, 3, 7, 9, 10, 5, 8, 4, 2, 1]) {
        return Err(AccountError::Checksum);
    }
    let bban = format!("{bank}{prefix}{number}");
    // kontrolní číslice: BBAN + „CZ00“ (C = 12, Z = 35) modulo 97
    let rest = format!("{bban}123500")
        .bytes()
        .fold(0u32, |acc, b| (acc * 10 + u32::from(b - b'0')) % 97);
    Ok(format!("CZ{:02}{bban}", 98 - rest))
}

fn mod11(digits: &str, weights: &[u32]) -> bool {
    let sum: u32 = digits
        .bytes()
        .zip(weights)
        .map(|(d, w)| u32::from(d - b'0') * w)
        .sum();
    sum.is_multiple_of(11)
}

/// BIC běžných českých bank podle kódu banky (u ostatních stačí IBAN).
pub fn czech_bic(bank_code: &str) -> Option<&'static str> {
    Some(match bank_code {
        "0100" => "KOMBCZPP",
        "0300" => "CEKOCZPP",
        "0600" => "AGBACZPP",
        "0800" => "GIBACZPX",
        "2010" => "FIOBCZPP",
        "2700" => "BACXCZPP",
        "3030" => "AIRACZPP",
        "5500" => "RZBCCZPP",
        "6210" => "BREXCZPP",
        _ => return None,
    })
}

/// IBAN rozdělený po čtveřicích pro čtení.
pub fn group_iban(iban: &str) -> String {
    iban.as_bytes()
        .chunks(4)
        .map(|c| String::from_utf8_lossy(c).into_owned())
        .collect::<Vec<_>>()
        .join(" ")
}

/// Text QR platby (SPD 1.0). Částka v Kč; `None` = částku zadá plátce.
pub fn spd(iban: &str, bic: Option<&str>, amount: Option<u32>, message: &str) -> String {
    let acc = match bic {
        Some(bic) => format!("{iban}+{bic}"),
        None => iban.to_string(),
    };
    let mut out = format!("SPD*1.0*ACC:{acc}");
    if let Some(amount) = amount.filter(|a| *a > 0) {
        out.push_str(&format!("*AM:{amount}.00"));
    }
    out.push_str("*CC:CZK");
    // hvězdička odděluje pole, zpráva má nejvýš 60 znaků
    let message: String = message.replace('*', "").chars().take(60).collect();
    if !message.is_empty() {
        out.push_str(&format!("*MSG:{message}"));
    }
    out
}

/// QR kód textu jako SVG.
pub fn qr_svg(text: &str) -> String {
    let code = QrCode::with_error_correction_level(text.as_bytes(), EcLevel::M)
        .expect("QR platba se vejde do QR kódu");
    code.render::<svg::Color<'_>>()
        .min_dimensions(220, 220)
        .quiet_zone(true)
        .build()
}

/// Údaje pro platbu na daný účet s danou částkou.
pub fn payment_for(account: &str, amount: Option<u32>) -> Result<Payment, AccountError> {
    let iban = czech_iban(account)?;
    let bic = czech_bic(&iban[4..8]);
    Ok(Payment {
        account: account.trim().to_string(),
        iban: group_iban(&iban),
        bic: bic.map(str::to_string),
        qr_svg: qr_svg(&spd(&iban, bic, amount, PAYMENT_MESSAGE)),
    })
}

/// Platba na účet autora; `None`, dokud účet není vyplněný.
pub fn payment(amount: Option<u32>) -> Option<Payment> {
    if ACCOUNT.is_empty() {
        return None;
    }
    payment_for(ACCOUNT, amount).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    // Účet z příkladů ČNB pro převod na IBAN (Česká spořitelna, veřejně známý vzor).
    const SAMPLE: &str = "19-2000145399/0800";

    #[test]
    fn iban_from_czech_account() {
        assert_eq!(czech_iban(SAMPLE).unwrap(), "CZ6508000000192000145399");
        assert_eq!(
            czech_iban(" 19 - 2000145399 / 0800 ").unwrap(),
            "CZ6508000000192000145399"
        );
        assert_eq!(
            group_iban("CZ6508000000192000145399"),
            "CZ65 0800 0000 1920 0014 5399"
        );
    }

    #[test]
    fn rejects_bad_accounts() {
        assert_eq!(czech_iban("2000145399"), Err(AccountError::Format));
        assert_eq!(czech_iban("19-2000145399/08"), Err(AccountError::Format));
        assert_eq!(
            czech_iban("19-2000145398/0800"),
            Err(AccountError::Checksum)
        );
    }

    #[test]
    fn spd_text() {
        let iban = "CZ6508000000192000145399";
        assert_eq!(
            spd(iban, Some("GIBACZPX"), Some(500), "Ancestry*2"),
            "SPD*1.0*ACC:CZ6508000000192000145399+GIBACZPX*AM:500.00*CC:CZK*MSG:Ancestry2"
        );
        assert_eq!(
            spd(iban, None, None, ""),
            "SPD*1.0*ACC:CZ6508000000192000145399*CC:CZK"
        );
        assert!(!spd(iban, None, Some(0), "").contains("AM:"));
    }

    #[test]
    fn author_account_is_valid() {
        let p = payment(Some(200)).expect("účet autora je platný");
        assert_eq!(p.iban, "CZ45 2010 0000 0021 0002 7066");
        assert_eq!(p.bic.as_deref(), Some("FIOBCZPP"));
    }

    #[test]
    fn payment_has_qr() {
        let p = payment_for(SAMPLE, Some(200)).unwrap();
        assert_eq!(p.bic.as_deref(), Some("GIBACZPX"));
        assert!(p.qr_svg.starts_with("<?xml") || p.qr_svg.contains("<svg"));
    }
}

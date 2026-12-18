//! Kódování textu ve starých souborech.

use encoding_rs::{UTF_8, WINDOWS_1250, WINDOWS_1252};

/// Převede bajty na text: UTF-8 (s BOM nebo platné UTF-8), jinak Windows-1250.
pub fn decode(bytes: &[u8]) -> String {
    if let Some(rest) = bytes.strip_prefix(&[0xEF, 0xBB, 0xBF]) {
        return UTF_8.decode_without_bom_handling(rest).0.into_owned();
    }
    match std::str::from_utf8(bytes) {
        Ok(s) => s.to_string(),
        Err(_) => WINDOWS_1250
            .decode_without_bom_handling(bytes)
            .0
            .into_owned(),
    }
}

/// Znaky, které se objeví, když se český text ve Windows-1250 omylem
/// přečte jako Windows-1252 (např. „konìm“ místo „koněm“, „Pøemek“ místo „Přemek“).
const MOJIBAKE: &[char] = &['ì', 'ø', 'è', 'ù', 'ò', 'ï', 'Ì', 'Ø', 'È', 'Ù', 'Ò', 'Ï'];

/// Opraví text poškozený záměnou kódování 1250/1252, pokud to jde bezpečně.
/// Vrací `None`, když oprava není potřeba.
pub fn repair_mojibake(s: &str) -> Option<String> {
    if !s.chars().any(|c| MOJIBAKE.contains(&c)) {
        return None;
    }
    let (bytes, _, had_errors) = WINDOWS_1252.encode(s);
    if had_errors {
        return None;
    }
    let (fixed, _, had_errors) = WINDOWS_1250.decode(&bytes);
    if had_errors || fixed == s {
        return None;
    }
    Some(fixed.into_owned())
}

/// Opraví text, pokud je to potřeba, a vrátí výsledek.
pub fn clean(s: &str) -> String {
    repair_mojibake(s).unwrap_or_else(|| s.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn repairs_mixed_encoding() {
        assert_eq!(
            clean("Dubišar Ladislav (s konìm)"),
            "Dubišar Ladislav (s koněm)"
        );
        assert_eq!(
            clean("Dubišarovi s vnouèetem Pøemkem"),
            "Dubišarovi s vnoučetem Přemkem"
        );
        assert_eq!(clean("Kateøina"), "Kateřina");
        assert_eq!(clean("Doležalová"), "Doležalová");
        assert_eq!(clean("Přemek"), "Přemek");
    }

    #[test]
    fn decodes_cp1250() {
        let bytes = WINDOWS_1250.encode("Doležal, Přemek").0;
        assert_eq!(decode(&bytes), "Doležal, Přemek");
        assert_eq!(decode("ěščř".as_bytes()), "ěščř");
    }
}

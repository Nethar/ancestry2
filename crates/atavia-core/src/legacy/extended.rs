//! Rozšíření formátu `.rodz` rozšířeného jinými programy (souřadnice, vlastní fotky a portréty).
//!
//! Ncestry ukládá rodokmen ve stejném souboru jako Ancestry 1, jen některé
//! údaje píše po svém:
//! - souřadnice GPS u narození, úmrtí, pohřbu, sňatku, bydliště, povolání
//!   a vzdělání (`<GPS>`, `<BurialGPS>`, `<WeddingGPS>` …),
//! - u svazku `<Married>` a `<Divorced>` (mají přednost před `<Type>`),
//! - fotky a dokumenty s `<PersonID>` a `<ArchivePath>` místo `<IDNumber>`,
//! - portrét v `<PhotoFile>` (cesta v archivu),
//! - pohlaví slovy (`muž`, `žena`) a logické hodnoty `True` / `False`.
//!
//! Vše se jen převede do běžných struktur Atavie; zpět do `.rodz` se nic
//! nezapisuje. Celý modul jde později smazat (spolu s voláními v `rodx.rs`
//! a `archive.rs`), běžných souborů Ancestry 1 se netýká.

use super::rodx::Node;
use super::{Coords, LegacyMedia, LegacyMediaKind, LegacyPartnership, LegacyTree};

/// Odkaz fotky nebo dokumentu na osobu, který se doplní po načtení osob.
pub(super) struct MediaLink {
    kind: LegacyMediaKind,
    number: i64,
    person: i64,
}

/// Rozebere souřadnice „50.2543, 15.6123“ (také s mezerou nebo středníkem
/// a s písmeny N/S/E/W). Vrací `None` pro prázdný nebo nesmyslný text.
pub fn parse_coords(raw: &str) -> Option<Coords> {
    let s = raw.trim();
    if s.is_empty() {
        return None;
    }
    let parts: Vec<&str> = if s.contains(';') {
        s.split(';').collect()
    } else {
        match s.matches(',').count() {
            0 => s.split_whitespace().collect(),
            1 => s.split(',').collect(),
            // desetinné čárky: „50,25, 15,61“
            3 => s.split(", ").collect(),
            _ => return None,
        }
    };
    if parts.len() != 2 {
        return None;
    }
    let lat = number(parts[0], 'N', 'S')?;
    let lon = number(parts[1], 'E', 'W')?;
    ((-90.0..=90.0).contains(&lat) && (-180.0..=180.0).contains(&lon) && (lat, lon) != (0.0, 0.0))
        .then_some((lat, lon))
}

fn number(raw: &str, pos: char, neg: char) -> Option<f64> {
    let mut s = raw.trim().replace(',', ".").replace('°', "");
    let mut sign = 1.0;
    for (c, sg) in [(pos, 1.0), (neg, -1.0)] {
        if let Some(rest) = s.strip_prefix(c).or_else(|| s.strip_suffix(c)) {
            s = rest.trim().to_string();
            sign = sg;
            break;
        }
    }
    s.parse::<f64>()
        .ok()
        .filter(|v| v.is_finite())
        .map(|v| v * sign)
}

/// Souřadnice v prvku `<GPS>` nebo v atributu `GPS`.
pub(super) fn coords_of(node: &Node) -> Option<Coords> {
    coords_in(node, &["GPS"]).or_else(|| node.attr("GPS").and_then(parse_coords))
}

/// Souřadnice v prvním vyplněném z uvedených prvků.
pub(super) fn coords_in(node: &Node, names: &[&str]) -> Option<Coords> {
    names.iter().find_map(|n| parse_coords(&node.s(n)))
}

/// Ženské pohlaví: Ancestry 1 píše `F`, Ncestry `žena`.
pub(super) fn is_female(gender: &str) -> bool {
    matches!(
        gender.trim().to_lowercase().as_str(),
        "f" | "ž" | "z" | "žena" | "zena" | "female"
    )
}

/// Cesta k portrétu v archivu (`<PhotoFile>`).
pub(super) fn portrait_path(node: &Node) -> Option<String> {
    let p = node.s("PhotoFile");
    (!p.trim().is_empty()).then(|| p.trim().to_string())
}

/// `<Married>` a `<Divorced>` mají přednost před `<Type>`: tyto programy nechávají
/// `Type` 1 i u partnerů, kteří nebyli oddáni.
pub(super) fn partnership_kind(node: &Node, p: &mut LegacyPartnership) {
    if node.child("Married").is_none() && node.child("Divorced").is_none() {
        return;
    }
    p.kind = if node.b("Divorced") {
        2
    } else if node.b("Married") {
        1
    } else {
        0
    };
}

/// Fotky a dokumenty v rozšířeném tvaru (bez `<IDNumber>`, s `<PersonID>`).
/// Dostanou čísla za posledním číslem z Ancestry 1; vazby na osoby se vrátí
/// a doplní se funkcí [`link_media`] po načtení osob.
pub(super) fn media<'a>(
    tree: &mut LegacyTree,
    items: impl Iterator<Item = &'a Node>,
    kind: LegacyMediaKind,
) -> Vec<MediaLink> {
    let mut links = Vec::new();
    let mut next = tree
        .media
        .iter()
        .filter(|m| m.kind == kind)
        .map(|m| m.number + 1)
        .max()
        .unwrap_or(0);
    for n in items {
        if n.child("IDNumber").is_some() {
            continue; // běžná položka Ancestry 1
        }
        let path = n.s("ArchivePath");
        if path.trim().is_empty() {
            continue; // původní fotka Ancestry 1, kterou Ncestry ztratil
        }
        let title = match n.s("Title") {
            t if !t.trim().is_empty() => t,
            _ => {
                let f = n.s("FileName");
                f.rsplit_once('.').map(|(a, _)| a.to_string()).unwrap_or(f)
            }
        };
        let file_type = path
            .rsplit_once('.')
            .map(|(_, e)| e.to_lowercase())
            .unwrap_or_else(|| "jpg".into());
        let comment = n.lines("Comment");
        let comment = if comment.is_empty() && !n.s("Comment").is_empty() {
            n.s("Comment").lines().map(str::to_string).collect()
        } else {
            comment
        };
        tree.media.push(LegacyMedia {
            kind,
            number: next,
            name: title,
            year: n.s("Year"),
            comment,
            file_type,
            linked_path: None,
            data: None,
            archive_path: Some(path),
        });
        if let Some(person) = n.i("PersonID") {
            links.push(MediaLink {
                kind,
                number: next,
                person,
            });
        }
        next += 1;
    }
    links
}

/// Připojí fotky a dokumenty z rozšířeného tvaru k osobám.
pub(super) fn link_media(tree: &mut LegacyTree, links: Vec<MediaLink>) {
    for l in links {
        if let Some(p) = tree.people.iter_mut().find(|p| p.number == l.person) {
            match l.kind {
                LegacyMediaKind::Photo => p.photos.push(l.number),
                LegacyMediaKind::Document => p.documents.push(l.number),
                LegacyMediaKind::File => p.files.push(l.number),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn coords() {
        assert_eq!(parse_coords("50.2543, 15.6123"), Some((50.2543, 15.6123)));
        assert_eq!(parse_coords("50.2543 15.6123"), Some((50.2543, 15.6123)));
        assert_eq!(parse_coords("50.2543;15.6123"), Some((50.2543, 15.6123)));
        assert_eq!(parse_coords("50,25, 15,61"), Some((50.25, 15.61)));
        assert_eq!(parse_coords("N50.5 E14.25"), Some((50.5, 14.25)));
        assert_eq!(parse_coords("50.5S, 14.25W"), Some((-50.5, -14.25)));
        assert_eq!(parse_coords(""), None);
        assert_eq!(parse_coords("Praha"), None);
        assert_eq!(parse_coords("95, 15"), None);
        assert_eq!(parse_coords("0, 0"), None);
    }

    #[test]
    fn female() {
        assert!(is_female("F") && is_female("žena") && is_female(" Žena "));
        assert!(!is_female("M") && !is_female("muž") && !is_female(""));
    }
}

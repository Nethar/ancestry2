//! Rozšířené hledání, skupiny, hromadné úpravy a mazání, oddělení rodokmenu a kontrola celého rodokmenu.
//!
//! - [`find`]: hledání ve slovech s volbou polí a hledání v datech,
//! - [`groups`]: skupiny osob (správce, naplnění, hromadné vyplnění, uzamčení),
//! - [`selection`]: výběr osob (předci, potomci …), nepřipojené osoby,
//!   hromadné mazání a nový rodokmen z vybraných osob,
//! - [`list_extras`]: místo narození a otec pro seznam osob vlevo.

pub mod duplicates;
pub mod find;
pub mod groups;
pub mod list_extras;
pub mod merge_persons;
pub mod selection;

pub use duplicates::DuplicatePair;
pub use find::{
    DateField, DateMode, DateQuery, HitMatch, SearchHit, SearchResult, TextField, TextQuery,
};
pub use groups::{FillField, GroupFill, GroupId, GroupInfo};
pub use merge_persons::{MergeFact, MergeSide, PersonMergePreview};
pub use selection::Expand;

/// Převede text na malá písmena bez diakritiky (pro hledání nezávislé na háčcích a čárkách).
pub fn fold(s: &str) -> String {
    s.chars()
        .flat_map(char::to_lowercase)
        .map(|c| match c {
            'á' | 'ä' | 'à' | 'â' | 'ã' | 'å' | 'ą' | 'ă' => 'a',
            'č' | 'ć' | 'ç' => 'c',
            'ď' | 'đ' => 'd',
            'é' | 'ě' | 'ë' | 'è' | 'ê' | 'ę' => 'e',
            'í' | 'ì' | 'î' | 'ï' => 'i',
            'ľ' | 'ĺ' | 'ł' => 'l',
            'ň' | 'ń' | 'ñ' => 'n',
            'ó' | 'ö' | 'ô' | 'ò' | 'õ' | 'ő' => 'o',
            'ř' | 'ŕ' => 'r',
            'š' | 'ś' | 'ş' | 'ș' => 's',
            'ť' | 'ţ' | 'ț' => 't',
            'ú' | 'ů' | 'ü' | 'ù' | 'û' | 'ű' => 'u',
            'ý' | 'ÿ' => 'y',
            'ž' | 'ź' | 'ż' => 'z',
            c => c,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    #[test]
    fn folds_diacritics() {
        assert_eq!(super::fold("Žluťoučký KŮŇ"), "zlutoucky kun");
        assert_eq!(super::fold("Łódź Müller"), "lodz muller");
    }
}

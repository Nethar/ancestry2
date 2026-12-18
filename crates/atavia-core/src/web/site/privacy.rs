//! Ochrana soukromí na webu: každý druh údaje lze skrýt nikdy, jen u žijících, nebo vždy.
//! Čtyři připravené profily odpovídají profilům Ancestry2HTML.

use serde::{Deserialize, Serialize};

/// Kdy údaj skrýt.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Hide {
    #[default]
    Never,
    Living,
    Always,
}

impl Hide {
    pub fn hides(self, living: bool) -> bool {
        match self {
            Hide::Never => false,
            Hide::Living => living,
            Hide::Always => true,
        }
    }
}

/// Druhy údajů, které lze skrýt.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Field {
    /// Datum a místo narození a křtu.
    Birth,
    /// Datum a místo úmrtí a pohřbu.
    Death,
    Residence,
    Occupation,
    Education,
    /// E-maily a telefony.
    Contact,
    Web,
    Religion,
    /// Národnost a státní občanství.
    Nationality,
    /// Vlastní údaje (custom1–5).
    Custom,
    /// Informace o matrikách.
    Registry,
    /// Poznámky a podrobnosti událostí (kmotři, svědci, příčina úmrtí …).
    Notes,
    Portrait,
    Photos,
    Documents,
    /// Ostatní soubory (osobní doklady).
    Files,
    MarriageDate,
    MarriagePlace,
}

impl Field {
    pub const ALL: [Field; 18] = [
        Field::Birth,
        Field::Death,
        Field::Residence,
        Field::Occupation,
        Field::Education,
        Field::Contact,
        Field::Web,
        Field::Religion,
        Field::Nationality,
        Field::Custom,
        Field::Registry,
        Field::Notes,
        Field::Portrait,
        Field::Photos,
        Field::Documents,
        Field::Files,
        Field::MarriageDate,
        Field::MarriagePlace,
    ];

    pub fn label(self) -> &'static str {
        crate::i18n::text(match self {
            Field::Birth => "web.field.birth",
            Field::Death => "web.field.death",
            Field::Residence => "web.field.residence",
            Field::Occupation => "web.field.occupation",
            Field::Education => "web.field.education",
            Field::Contact => "web.field.contact",
            Field::Web => "web.field.web",
            Field::Religion => "web.field.religion",
            Field::Nationality => "web.field.nationality",
            Field::Custom => "web.field.custom",
            Field::Registry => "web.field.registry",
            Field::Notes => "web.field.notes",
            Field::Portrait => "web.field.portrait",
            Field::Photos => "web.field.photos",
            Field::Documents => "web.field.documents",
            Field::Files => "web.field.files",
            Field::MarriageDate => "web.field.marriage_date",
            Field::MarriagePlace => "web.field.marriage_place",
        })
    }
}

/// Připravené profily ochrany soukromí.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Profile {
    /// Pro příbuzné: nic se neskrývá.
    Relatives,
    /// Pro známé: skryté kontakty, u žijících matriky a doklady.
    Friends,
    /// Pro veřejnost: u žijících skoro vše kromě jména.
    Public,
    /// Pro veřejnost, přísněji: navíc vždy matriky a doklady, u žijících portréty a místo sňatku.
    PublicStrict,
}

impl Profile {
    pub const ALL: [Profile; 4] = [
        Profile::Relatives,
        Profile::Friends,
        Profile::Public,
        Profile::PublicStrict,
    ];

    pub fn label(self) -> &'static str {
        crate::i18n::text(match self {
            Profile::Relatives => "web.profile.relatives",
            Profile::Friends => "web.profile.friends",
            Profile::Public => "web.profile.public",
            Profile::PublicStrict => "web.profile.public_strict",
        })
    }

    pub fn privacy(self) -> Privacy {
        use Field::*;
        use Hide::*;
        let rules: Vec<(Field, Hide)> = match self {
            Profile::Relatives => vec![],
            Profile::Friends => vec![(Contact, Always), (Registry, Living), (Files, Living)],
            Profile::Public => vec![
                (Birth, Living),
                (Residence, Living),
                (Occupation, Living),
                (Education, Living),
                (Contact, Always),
                (Religion, Living),
                (Nationality, Living),
                (Custom, Living),
                (Registry, Living),
                (Notes, Living),
                (Photos, Living),
                (Documents, Living),
                (Files, Living),
                (MarriageDate, Living),
            ],
            Profile::PublicStrict => vec![
                (Birth, Living),
                (Residence, Living),
                (Occupation, Living),
                (Education, Living),
                (Contact, Always),
                (Religion, Living),
                (Nationality, Living),
                (Custom, Living),
                (Registry, Always),
                (Notes, Living),
                (Portrait, Living),
                (Photos, Living),
                (Documents, Living),
                (Files, Always),
                (MarriageDate, Living),
                (MarriagePlace, Living),
            ],
        };
        Privacy {
            rules: Field::ALL
                .iter()
                .map(|&f| {
                    let hide = rules
                        .iter()
                        .find(|(g, _)| *g == f)
                        .map(|r| r.1)
                        .unwrap_or_default();
                    FieldRule { field: f, hide }
                })
                .collect(),
            omit_living: false,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct FieldRule {
    pub field: Field,
    pub hide: Hide,
}

/// Nastavení soukromí pro export.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Privacy {
    pub rules: Vec<FieldRule>,
    /// Žijící osoby na web vůbec nedávat.
    pub omit_living: bool,
}

impl Default for Privacy {
    fn default() -> Self {
        Profile::Relatives.privacy()
    }
}

impl Privacy {
    pub fn rule(&self, field: Field) -> Hide {
        self.rules
            .iter()
            .find(|r| r.field == field)
            .map(|r| r.hide)
            .unwrap_or_default()
    }

    pub fn hides(&self, field: Field, living: bool) -> bool {
        self.rule(field).hides(living)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn profiles() {
        let p = Profile::Relatives.privacy();
        assert!(Field::ALL.iter().all(|&f| !p.hides(f, true)));
        let p = Profile::Public.privacy();
        assert!(p.hides(Field::Birth, true));
        assert!(!p.hides(Field::Birth, false));
        assert!(p.hides(Field::Contact, false));
        assert!(!p.hides(Field::Death, true));
        let p = Profile::PublicStrict.privacy();
        assert!(p.hides(Field::Registry, false));
        assert_eq!(p.rules.len(), Field::ALL.len());
    }
}

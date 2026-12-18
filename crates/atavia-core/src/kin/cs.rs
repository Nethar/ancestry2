//! Pojmenování příbuzenských vztahů česky (otec, prastrýc, sestřenice 2. stupně,
//! manželka bratrance z otcovy strany …).

use super::{BloodRel, Link, RelName};
use crate::model::Sex;

fn pra(n: u32) -> String {
    "pra".repeat(n as usize)
}

fn pick(sex: Sex, male: &str, female: &str, unknown: &str) -> String {
    match sex {
        Sex::Male => male,
        Sex::Female => female,
        Sex::Unknown => unknown,
    }
    .to_string()
}

/// Pokrevní vztah bez strany („bratranec“, „prababička“).
fn blood_name(ga: u32, gb: u32, sex: Sex, half: bool) -> String {
    match (ga, gb) {
        (0, 0) => "táž osoba".into(),
        (0, 1) => pick(sex, "syn", "dcera", "dítě"),
        (0, 2) => pick(sex, "vnuk", "vnučka", "vnouče"),
        (0, g) => {
            let p = pra(g - 2);
            pick(
                sex,
                &format!("{p}vnuk"),
                &format!("{p}vnučka"),
                &format!("{p}vnouče"),
            )
        }
        (1, 0) => pick(sex, "otec", "matka", "rodič"),
        (2, 0) => pick(sex, "děd", "babička", "prarodič"),
        (g, 0) => {
            let p = pra(g - 2);
            pick(
                sex,
                &format!("{p}děd"),
                &format!("{p}babička"),
                &format!("{p}rodič"),
            )
        }
        (1, 1) => {
            let base = pick(sex, "bratr", "sestra", "sourozenec");
            if half {
                format!("nevlastní {base}")
            } else {
                base
            }
        }
        (1, g) => {
            let p = pra(g - 2);
            pick(
                sex,
                &format!("{p}synovec"),
                &format!("{p}neteř"),
                &format!("{p}synovec/{p}neteř"),
            )
        }
        (g, 1) => {
            let p = pra(g - 2);
            pick(
                sex,
                &format!("{p}strýc"),
                &format!("{p}teta"),
                &format!("{p}strýc/{p}teta"),
            )
        }
        (2, 2) => pick(sex, "bratranec", "sestřenice", "bratranec/sestřenice"),
        (a, b) if a == b => {
            let base = pick(sex, "bratranec", "sestřenice", "bratranec/sestřenice");
            format!("{base} {}. stupně", a - 1)
        }
        (a, b) => {
            let cousin = pick(sex, "bratranec", "sestřenice", "bratranec/sestřenice");
            let n = a.min(b) - 1;
            let degree = if n == 1 {
                String::new()
            } else {
                format!(" {n}. stupně")
            };
            let diff = a.abs_diff(b);
            let dir = if a > b { "starší" } else { "mladší" };
            let by = match diff {
                1 => "o generaci".to_string(),
                2..=4 => format!("o {diff} generace"),
                _ => format!("o {diff} generací"),
            };
            format!("{cousin}{degree} {by} {dir}")
        }
    }
}

/// „ z otcovy strany“ (jen u vzdálenějších příbuzných, kde je strana jasná).
fn side(rel: &BloodRel) -> &'static str {
    match rel.side {
        Some(Sex::Male) => " z otcovy strany",
        Some(Sex::Female) => " z matčiny strany",
        _ => "",
    }
}

/// 2. pád nejběžnějších pojmenování („manželka bratrance“).
fn genitive(name: &str) -> Option<String> {
    let table = [
        ("otec", "otce"),
        ("matka", "matky"),
        ("rodič", "rodiče"),
        ("bratr", "bratra"),
        ("sestra", "sestry"),
        ("sourozenec", "sourozence"),
        ("syn", "syna"),
        ("dcera", "dcery"),
        ("dítě", "dítěte"),
        ("vnuk", "vnuka"),
        ("vnučka", "vnučky"),
        ("děd", "děda"),
        ("babička", "babičky"),
        ("strýc", "strýce"),
        ("teta", "tety"),
        ("bratranec", "bratrance"),
        ("sestřenice", "sestřenice"),
        ("synovec", "synovce"),
        ("neteř", "neteře"),
        ("manžel", "manžela"),
        ("manželka", "manželky"),
        ("partner", "partnera"),
        ("partnerka", "partnerky"),
    ];
    // „nevlastní bratr“ → „nevlastního bratra“, „prastrýc“ → „prastrýce“
    let (prefix, word) = match name.strip_prefix("nevlastní ") {
        Some(rest) => ("nevlastního ", rest),
        None => ("", name),
    };
    let stem = word.trim_start_matches("pra");
    let pras = &word[..word.len() - stem.len()];
    table
        .iter()
        .find(|(n, _)| *n == stem)
        .map(|(_, g)| format!("{prefix}{pras}{g}"))
}

fn partner_name(kind: &str, sex: Sex) -> String {
    match kind {
        "married" => pick(sex, "manžel", "manželka", "manžel/manželka"),
        "divorced" => pick(
            sex,
            "bývalý manžel",
            "bývalá manželka",
            "bývalý manžel/manželka",
        ),
        _ => pick(sex, "partner", "partnerka", "partner/partnerka"),
    }
}

pub(super) fn name(rel: &RelName) -> String {
    match rel {
        RelName::Blood(b) => format!("{}{}", blood_name(b.ga, b.gb, b.sex, b.half), side(b)),
        RelName::Partner { kind, sex } => partner_name(kind, *sex),
        RelName::PartnersRelative {
            rel: b,
            partner_kind,
            partner_sex,
        } => match (b.ga, b.gb, b.sex) {
            (1, 0, Sex::Male) => "tchán".into(),
            (1, 0, Sex::Female) => "tchyně".into(),
            (1, 1, Sex::Male) => "švagr".into(),
            (1, 1, Sex::Female) => "švagrová".into(),
            (0, 1, Sex::Male) => "nevlastní syn".into(),
            (0, 1, Sex::Female) => "nevlastní dcera".into(),
            _ => {
                let full = name(&RelName::Blood(*b));
                match genitive(&partner_name(partner_kind, *partner_sex)) {
                    Some(gp) => format!("{full} {gp}"),
                    None => format!("{full} (příbuzný partnera)"),
                }
            }
        },
        RelName::RelativesPartner { rel: b, kind, sex } => {
            let q = b.sex;
            match (b.ga, b.gb, q, sex) {
                (0, 1, _, Sex::Male) => "zeť".into(),
                (0, 1, _, Sex::Female) => "snacha".into(),
                (1, 1, Sex::Male | Sex::Female, Sex::Male) => "švagr".into(),
                (1, 1, Sex::Male | Sex::Female, Sex::Female) => "švagrová".into(),
                (1, 0, Sex::Male | Sex::Female, Sex::Male) => "nevlastní otec".into(),
                (1, 0, Sex::Male | Sex::Female, Sex::Female) => "nevlastní matka".into(),
                _ => {
                    let partner = partner_name(kind, *sex);
                    let base = blood_name(b.ga, b.gb, q, b.half);
                    match genitive(&base) {
                        Some(gb) => format!("{partner} {gb}{}", side(b)),
                        None => format!("{partner} příbuzného ({})", name(&RelName::Blood(*b))),
                    }
                }
            }
        }
        RelName::Distant => "vzdálený příbuzný přes sňatky".into(),
    }
}

pub(super) fn link(link: Link) -> String {
    match link {
        Link::Parent(sex) => pick(sex, "otec", "matka", "rodič"),
        Link::Child(sex) => pick(sex, "syn", "dcera", "dítě"),
        Link::Partner(kind, sex) => partner_name(kind, sex),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names() {
        assert_eq!(blood_name(2, 2, Sex::Male, false), "bratranec");
        assert_eq!(blood_name(3, 3, Sex::Female, false), "sestřenice 2. stupně");
        assert_eq!(blood_name(0, 4, Sex::Male, false), "prapravnuk");
        assert_eq!(blood_name(3, 0, Sex::Female, false), "prababička");
        assert_eq!(blood_name(3, 1, Sex::Male, false), "prastrýc");
        assert_eq!(blood_name(1, 1, Sex::Male, true), "nevlastní bratr");
        assert_eq!(
            blood_name(2, 3, Sex::Male, false),
            "bratranec o generaci mladší"
        );
        assert_eq!(genitive("prastrýc").as_deref(), Some("prastrýce"));
        assert_eq!(
            genitive("nevlastní bratr").as_deref(),
            Some("nevlastního bratra")
        );
    }
}

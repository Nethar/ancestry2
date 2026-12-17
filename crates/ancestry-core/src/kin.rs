//! Příbuzní a příbuzenské vztahy: seznamy příbuzných osoby (bratři, tety,
//! bratranci, švagři…) a pojmenování vztahu mezi dvěma osobami s cestou
//! přes rodokmen.

use std::collections::{BTreeSet, HashMap, VecDeque};

use serde::{Deserialize, Serialize};

use crate::card::PersonRef;
use crate::model::{PersonId, Sex};
use crate::store::{Store, StoreError};

/// Druh příbuzných (nabídka Příbuzní z Ancestry 1).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Kin {
    Parents,
    Partners,
    Brothers,
    Sisters,
    Siblings,
    Sons,
    Daughters,
    Children,
    Grandsons,
    Granddaughters,
    Grandchildren,
    Grandfathers,
    Grandmothers,
    Grandparents,
    Uncles,
    Aunts,
    UnclesAndAunts,
    MaleCousins,
    FemaleCousins,
    Cousins,
    Nephews,
    Nieces,
    NephewsAndNieces,
    SonsInLaw,
    DaughtersInLaw,
    ParentsInLaw,
    BrothersInLaw,
    SistersInLaw,
    Ancestors,
    Descendants,
}

/// Krok na cestě mezi dvěma osobami: osoba a čím je předchozí osobě.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PathStep {
    pub person: PersonRef,
    /// Vztah k předchozí osobě na cestě („otec“, „dcera“, „manželka“); u první prázdný.
    pub link: String,
}

/// Vztah osoby `to` k osobě `from`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Relationship {
    /// Pojmenování, čím je `to` osobě `from` („bratranec z otcovy strany“).
    pub name: String,
    /// Pokrevní příbuzenství (jinak přes partnerství).
    pub blood: bool,
    /// Cesta od `from` k `to` (nejkratší).
    pub path: Vec<PathStep>,
    /// Nejbližší společní předci (u pokrevních příbuzných).
    pub common_ancestors: Vec<PersonRef>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Edge {
    Parent,
    Child,
    Partner,
}

/// Rodokmen v paměti: rodiče, děti a partneři každé osoby.
struct Graph {
    sex: HashMap<PersonId, Sex>,
    parents: HashMap<PersonId, Vec<PersonId>>,
    children: HashMap<PersonId, Vec<PersonId>>,
    /// Partner a druh svazku („married“, „divorced“, „partners“).
    partners: HashMap<PersonId, Vec<(PersonId, String)>>,
}

impl Graph {
    fn load(store: &Store) -> Result<Self, StoreError> {
        let conn = &store.conn;
        let mut sex = HashMap::new();
        let mut stmt = conn.prepare("SELECT id, sex FROM person")?;
        for row in stmt.query_map([], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?)))? {
            let (id, s) = row?;
            sex.insert(id, Sex::from_code(&s));
        }
        let mut g = Graph {
            sex,
            parents: HashMap::new(),
            children: HashMap::new(),
            partners: HashMap::new(),
        };
        let mut families: HashMap<i64, (Option<PersonId>, Option<PersonId>)> = HashMap::new();
        let mut stmt = conn.prepare("SELECT id, kind, partner1, partner2 FROM family")?;
        for row in stmt.query_map([], |r| {
            Ok((
                r.get::<_, i64>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, Option<PersonId>>(2)?,
                r.get::<_, Option<PersonId>>(3)?,
            ))
        })? {
            let (id, kind, p1, p2) = row?;
            families.insert(id, (p1, p2));
            if let (Some(a), Some(b)) = (p1, p2) {
                g.partners.entry(a).or_default().push((b, kind.clone()));
                g.partners.entry(b).or_default().push((a, kind));
            }
        }
        let mut stmt = conn.prepare(
            "SELECT family_id, person_id FROM family_child ORDER BY family_id, position, person_id",
        )?;
        for row in stmt.query_map([], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, PersonId>(1)?)))? {
            let (family, child) = row?;
            let Some(&(p1, p2)) = families.get(&family) else {
                continue;
            };
            for p in [p1, p2].into_iter().flatten() {
                let ps = g.parents.entry(child).or_default();
                if !ps.contains(&p) {
                    ps.push(p);
                }
                let cs = g.children.entry(p).or_default();
                if !cs.contains(&child) {
                    cs.push(child);
                }
            }
        }
        Ok(g)
    }

    fn sex(&self, id: PersonId) -> Sex {
        self.sex.get(&id).copied().unwrap_or(Sex::Unknown)
    }
    fn parents(&self, id: PersonId) -> &[PersonId] {
        self.parents.get(&id).map_or(&[], |v| v.as_slice())
    }
    fn children(&self, id: PersonId) -> &[PersonId] {
        self.children.get(&id).map_or(&[], |v| v.as_slice())
    }
    fn partners(&self, id: PersonId) -> impl Iterator<Item = PersonId> + '_ {
        self.partners
            .get(&id)
            .into_iter()
            .flatten()
            .map(|(p, _)| *p)
    }
    fn union_kind(&self, a: PersonId, b: PersonId) -> &str {
        self.partners
            .get(&a)
            .and_then(|v| v.iter().find(|(p, _)| *p == b))
            .map_or("partners", |(_, k)| k.as_str())
    }

    fn siblings(&self, id: PersonId) -> Vec<PersonId> {
        let mut out = Vec::new();
        for &p in self.parents(id) {
            for &c in self.children(p) {
                if c != id && !out.contains(&c) {
                    out.push(c);
                }
            }
        }
        out
    }

    /// Osoby o `n` generací výš (rodiče = 1).
    fn up(&self, id: PersonId, n: u32) -> Vec<PersonId> {
        let mut level = vec![id];
        for _ in 0..n {
            let mut next = Vec::new();
            for p in level {
                for &q in self.parents(p) {
                    if !next.contains(&q) {
                        next.push(q);
                    }
                }
            }
            level = next;
        }
        level
    }

    /// Osoby o `n` generací níž (děti = 1).
    fn down(&self, id: PersonId, n: u32) -> Vec<PersonId> {
        let mut level = vec![id];
        for _ in 0..n {
            let mut next = Vec::new();
            for p in level {
                for &q in self.children(p) {
                    if !next.contains(&q) {
                        next.push(q);
                    }
                }
            }
            level = next;
        }
        level
    }

    /// Všichni předci s počtem generací (nejbližší cesta), bez cyklů.
    fn ancestors(&self, id: PersonId) -> HashMap<PersonId, u32> {
        let mut depth = HashMap::from([(id, 0)]);
        let mut queue = VecDeque::from([id]);
        while let Some(p) = queue.pop_front() {
            let d = depth[&p];
            for &q in self.parents(p) {
                if let std::collections::hash_map::Entry::Vacant(e) = depth.entry(q) {
                    e.insert(d + 1);
                    queue.push_back(q);
                }
            }
        }
        depth
    }

    fn descendants(&self, id: PersonId) -> Vec<PersonId> {
        let mut seen = BTreeSet::from([id]);
        let mut out = Vec::new();
        let mut queue = VecDeque::from([id]);
        while let Some(p) = queue.pop_front() {
            for &c in self.children(p) {
                if seen.insert(c) {
                    out.push(c);
                    queue.push_back(c);
                }
            }
        }
        out
    }

    fn of_sex(&self, ids: Vec<PersonId>, sex: Sex) -> Vec<PersonId> {
        ids.into_iter().filter(|&i| self.sex(i) == sex).collect()
    }

    fn kin(&self, id: PersonId, kind: Kin) -> Vec<PersonId> {
        use Kin::*;
        let m = Sex::Male;
        let f = Sex::Female;
        let uniq = |v: Vec<PersonId>| -> Vec<PersonId> {
            let mut seen = BTreeSet::new();
            v.into_iter()
                .filter(|&x| x != id && seen.insert(x))
                .collect()
        };
        match kind {
            Parents => self.parents(id).to_vec(),
            Partners => uniq(self.partners(id).collect()),
            Brothers => self.of_sex(self.siblings(id), m),
            Sisters => self.of_sex(self.siblings(id), f),
            Siblings => self.siblings(id),
            Sons => self.of_sex(self.children(id).to_vec(), m),
            Daughters => self.of_sex(self.children(id).to_vec(), f),
            Children => self.children(id).to_vec(),
            Grandsons => self.of_sex(self.down(id, 2), m),
            Granddaughters => self.of_sex(self.down(id, 2), f),
            Grandchildren => self.down(id, 2),
            Grandfathers => self.of_sex(self.up(id, 2), m),
            Grandmothers => self.of_sex(self.up(id, 2), f),
            Grandparents => self.up(id, 2),
            UnclesAndAunts => uniq(
                self.parents(id)
                    .iter()
                    .flat_map(|&p| self.siblings(p))
                    .collect(),
            ),
            Uncles => self.of_sex(self.kin(id, UnclesAndAunts), m),
            Aunts => self.of_sex(self.kin(id, UnclesAndAunts), f),
            Cousins => uniq(
                self.kin(id, UnclesAndAunts)
                    .into_iter()
                    .flat_map(|u| self.children(u).to_vec())
                    .filter(|c| !self.siblings(id).contains(c))
                    .collect(),
            ),
            MaleCousins => self.of_sex(self.kin(id, Cousins), m),
            FemaleCousins => self.of_sex(self.kin(id, Cousins), f),
            NephewsAndNieces => uniq(
                self.siblings(id)
                    .into_iter()
                    .flat_map(|s| self.children(s).to_vec())
                    .collect(),
            ),
            Nephews => self.of_sex(self.kin(id, NephewsAndNieces), m),
            Nieces => self.of_sex(self.kin(id, NephewsAndNieces), f),
            SonsInLaw => self.of_sex(
                uniq(
                    self.children(id)
                        .iter()
                        .flat_map(|&c| self.partners(c).collect::<Vec<_>>())
                        .collect(),
                ),
                m,
            ),
            DaughtersInLaw => self.of_sex(
                uniq(
                    self.children(id)
                        .iter()
                        .flat_map(|&c| self.partners(c).collect::<Vec<_>>())
                        .collect(),
                ),
                f,
            ),
            ParentsInLaw => uniq(
                self.partners(id)
                    .flat_map(|p| self.parents(p).to_vec())
                    .collect(),
            ),
            BrothersInLaw | SistersInLaw => {
                let sex = if kind == BrothersInLaw { m } else { f };
                // sourozenci partnerů a partneři sourozenců
                let mut v: Vec<PersonId> =
                    self.partners(id).flat_map(|p| self.siblings(p)).collect();
                v.extend(
                    self.siblings(id)
                        .into_iter()
                        .flat_map(|s| self.partners(s).collect::<Vec<_>>()),
                );
                self.of_sex(uniq(v), sex)
            }
            Ancestors => {
                let mut a: Vec<(PersonId, u32)> = self
                    .ancestors(id)
                    .into_iter()
                    .filter(|&(p, _)| p != id)
                    .collect();
                a.sort_by_key(|&(p, d)| (d, p));
                a.into_iter().map(|(p, _)| p).collect()
            }
            Descendants => self.descendants(id),
        }
    }

    /// Nejkratší cesta po vazbách rodič – dítě – partner (BFS).
    fn path(
        &self,
        from: PersonId,
        to: PersonId,
        allow_partner: bool,
    ) -> Option<Vec<(PersonId, Edge)>> {
        let mut prev: HashMap<PersonId, (PersonId, Edge)> = HashMap::new();
        let mut queue = VecDeque::from([from]);
        let mut seen = BTreeSet::from([from]);
        while let Some(p) = queue.pop_front() {
            if p == to {
                let mut out = vec![];
                let mut cur = to;
                while cur != from {
                    let (before, edge) = prev[&cur];
                    out.push((cur, edge));
                    cur = before;
                }
                out.reverse();
                return Some(out);
            }
            let mut next: Vec<(PersonId, Edge)> = Vec::new();
            next.extend(self.parents(p).iter().map(|&q| (q, Edge::Parent)));
            next.extend(self.children(p).iter().map(|&q| (q, Edge::Child)));
            if allow_partner {
                next.extend(self.partners(p).map(|q| (q, Edge::Partner)));
            }
            for (q, e) in next {
                if seen.insert(q) {
                    prev.insert(q, (p, e));
                    queue.push_back(q);
                }
            }
        }
        None
    }
}

// ---- pojmenování vztahů ----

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

/// Pokrevní vztah: osoba `to` je o `gb` generací pod společným předkem,
/// osoba `from` o `ga`.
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

/// Pojmenování pokrevního vztahu `to` k `from`, je-li.
struct Blood {
    name: String,
    ga: u32,
    common: Vec<PersonId>,
}

fn blood(g: &Graph, from: PersonId, to: PersonId) -> Option<Blood> {
    let a = g.ancestors(from);
    let b = g.ancestors(to);
    let best = a
        .iter()
        .filter_map(|(p, da)| b.get(p).map(|db| (*da + db, *da, *db)))
        .min()?;
    let (_, ga, gb) = best;
    let common: Vec<PersonId> = a
        .iter()
        .filter(|(p, da)| **da == ga && b.get(p) == Some(&gb))
        .map(|(p, _)| *p)
        .collect();
    // sourozenci se jen jedním společným rodičem jsou nevlastní
    let half = ga == 1 && gb == 1 && common.len() == 1;
    let mut name = blood_name(ga, gb, g.sex(to), half);
    if ga >= 2 {
        // z otcovy nebo matčiny strany: podle rodiče osoby `from`, přes kterého vede cesta
        let mut side: Vec<Sex> = g
            .parents(from)
            .iter()
            .filter(|&&p| {
                let up = g.ancestors(p);
                common.iter().any(|c| up.get(c) == Some(&(ga - 1)))
            })
            .map(|&p| g.sex(p))
            .collect();
        side.dedup();
        if side.len() == 1 {
            match side.first() {
                Some(Sex::Male) => name.push_str(" z otcovy strany"),
                Some(Sex::Female) => name.push_str(" z matčiny strany"),
                _ => {}
            }
        }
    }
    Some(Blood { name, ga, common })
}

fn affinal(g: &Graph, from: PersonId, to: PersonId) -> Option<String> {
    // přímo partneři
    if g.partners(from).any(|p| p == to) {
        return Some(partner_name(g.union_kind(from, to), g.sex(to)));
    }
    let sex = g.sex(to);
    let mut options: Vec<(u32, String)> = Vec::new();
    // `to` je pokrevní příbuzný partnera osoby `from`
    for p in g.partners(from) {
        if let Some(b) = blood(g, p, to) {
            let partner = partner_name(g.union_kind(from, p), g.sex(p));
            let base = b.name.split(" z ").next().unwrap_or(&b.name).to_string();
            let name = match base.as_str() {
                "otec" => "tchán".to_string(),
                "matka" => "tchyně".to_string(),
                "bratr" | "nevlastní bratr" => "švagr".to_string(),
                "sestra" | "nevlastní sestra" => "švagrová".to_string(),
                "syn" => "nevlastní syn".to_string(),
                "dcera" => "nevlastní dcera".to_string(),
                _ => match genitive(&partner) {
                    Some(gp) => format!("{} {gp}", b.name),
                    None => format!("{} (příbuzný partnera)", b.name),
                },
            };
            options.push((b.ga + 1, name));
        }
    }
    // `to` je partner pokrevního příbuzného osoby `from`
    for q in g.partners(to) {
        if let Some(b) = blood(g, from, q) {
            let base = b.name.split(" z ").next().unwrap_or(&b.name).to_string();
            let name = match base.as_str() {
                "syn" | "dcera" | "dítě" if sex == Sex::Male => "zeť".to_string(),
                "syn" | "dcera" | "dítě" if sex == Sex::Female => "snacha".to_string(),
                "bratr" | "sestra" | "nevlastní bratr" | "nevlastní sestra" if sex == Sex::Male => {
                    "švagr".to_string()
                }
                "bratr" | "sestra" | "nevlastní bratr" | "nevlastní sestra"
                    if sex == Sex::Female =>
                {
                    "švagrová".to_string()
                }
                "otec" | "matka" if sex == Sex::Male => "nevlastní otec".to_string(),
                "otec" | "matka" if sex == Sex::Female => "nevlastní matka".to_string(),
                _ => {
                    let partner = partner_name(g.union_kind(to, q), sex);
                    match genitive(&base) {
                        Some(gb) => {
                            let side = b.name.strip_prefix(&base).unwrap_or("");
                            format!("{partner} {gb}{side}")
                        }
                        None => format!("{partner} příbuzného ({})", b.name),
                    }
                }
            };
            options.push((b.ga + 1, name));
        }
    }
    options.sort();
    options.into_iter().next().map(|(_, n)| n)
}

fn link_name(g: &Graph, prev: PersonId, cur: PersonId, edge: Edge) -> String {
    let sex = g.sex(cur);
    match edge {
        Edge::Parent => pick(sex, "otec", "matka", "rodič"),
        Edge::Child => pick(sex, "syn", "dcera", "dítě"),
        Edge::Partner => partner_name(g.union_kind(prev, cur), sex),
    }
}

impl Store {
    /// Příbuzní osoby daného druhu.
    pub fn kin(&self, person: PersonId, kind: Kin) -> Result<Vec<PersonRef>, StoreError> {
        let g = Graph::load(self)?;
        self.refs(g.kin(person, kind))
    }

    /// Čím je osoba `to` osobě `from`, s cestou přes rodokmen.
    /// `None`, když spolu nejsou nijak spojené.
    pub fn relationship(
        &self,
        from: PersonId,
        to: PersonId,
    ) -> Result<Option<Relationship>, StoreError> {
        let g = Graph::load(self)?;
        let blood_rel = blood(&g, from, to);
        let (name, is_blood, common) = match blood_rel {
            Some(b) => (b.name, true, b.common),
            None => match affinal(&g, from, to) {
                Some(n) => (n, false, Vec::new()),
                None => ("vzdálený příbuzný přes sňatky".into(), false, Vec::new()),
            },
        };
        // cesta: u pokrevních jen přes rodiče a děti, jinak i přes partnery
        let path = if is_blood {
            g.path(from, to, false)
        } else {
            None
        }
        .or_else(|| g.path(from, to, true));
        let Some(path) = path else {
            return Ok(None);
        };
        let mut steps = Vec::new();
        if let Some(r) = self.person_ref(from)? {
            steps.push(PathStep {
                person: r,
                link: String::new(),
            });
        }
        let mut prev = from;
        for (p, e) in path {
            if let Some(r) = self.person_ref(p)? {
                steps.push(PathStep {
                    person: r,
                    link: link_name(&g, prev, p, e),
                });
            }
            prev = p;
        }
        Ok(Some(Relationship {
            name,
            blood: is_blood,
            path: steps,
            common_ancestors: self.refs(common)?,
        }))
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

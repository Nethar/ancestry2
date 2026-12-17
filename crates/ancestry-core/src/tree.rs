//! Data pro stromy: výřez rodokmenu kolem jedné osoby (předci a potomci
//! do zvoleného počtu generací, případně sourozenci a jen mužská nebo ženská
//! linie předků). Rozvržení stromu dělá uživatelské rozhraní.

use std::collections::{BTreeMap, HashSet};

use serde::{Deserialize, Serialize};

use crate::card::PersonRef;
use crate::model::{FamilyId, PersonId, Sex};
use crate::store::{Store, StoreError};

/// Rodina ve výřezu: partneři a děti, které do výřezu patří.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TreeFamily {
    pub id: FamilyId,
    pub kind: String,
    pub partner1: Option<PersonId>,
    pub partner2: Option<PersonId>,
    pub children: Vec<PersonId>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TreeGraph {
    pub root: PersonId,
    pub people: Vec<PersonRef>,
    pub families: Vec<TreeFamily>,
    /// Osoby, jejichž rodiče existují, ale do výřezu se nevešli.
    pub more_ancestors: Vec<PersonId>,
    /// Osoby, které mají partnery nebo děti mimo výřez.
    pub more_descendants: Vec<PersonId>,
}

/// Kterými rodiči se pokračuje k předkům.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TreeLine {
    /// Oba rodiče (rodový vývod).
    #[default]
    All,
    /// Jen otcové (agnátní vývod).
    Agnatic,
    /// Jen matky (kognátní vývod).
    Cognatic,
}

/// Co dalšího patří do výřezu.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct TreeOptions {
    /// Sourozenci osoby a jejich potomci (strom příbuzenstva).
    pub siblings: bool,
    pub line: TreeLine,
}

struct Builder<'a> {
    store: &'a Store,
    people: BTreeMap<PersonId, PersonRef>,
    families: BTreeMap<FamilyId, TreeFamily>,
    more_ancestors: HashSet<PersonId>,
    more_descendants: HashSet<PersonId>,
    line: TreeLine,
}

impl Builder<'_> {
    fn person(&mut self, id: PersonId) -> Result<(), StoreError> {
        if !self.people.contains_key(&id)
            && let Some(r) = self.store.person_ref(id)?
        {
            self.people.insert(id, r);
        }
        Ok(())
    }

    fn family(&mut self, id: FamilyId) -> Result<&mut TreeFamily, StoreError> {
        if !self.families.contains_key(&id) {
            let f = self.store.conn.query_row(
                "SELECT id, kind, partner1, partner2 FROM family WHERE id = ?1",
                [id],
                |r| {
                    Ok(TreeFamily {
                        id: r.get(0)?,
                        kind: r.get(1)?,
                        partner1: r.get(2)?,
                        partner2: r.get(3)?,
                        children: Vec::new(),
                    })
                },
            )?;
            for p in [f.partner1, f.partner2].into_iter().flatten() {
                self.person(p)?;
            }
            self.families.insert(id, f);
        }
        Ok(self.families.get_mut(&id).expect("rodina je ve výřezu"))
    }

    fn add_child(&mut self, family: FamilyId, child: PersonId) -> Result<(), StoreError> {
        self.person(child)?;
        let f = self.family(family)?;
        if !f.children.contains(&child) {
            f.children.push(child);
        }
        Ok(())
    }

    fn parent_families(&self, child: PersonId) -> Result<Vec<FamilyId>, StoreError> {
        let mut stmt = self.store.conn.prepare_cached(
            "SELECT family_id FROM family_child WHERE person_id = ?1 ORDER BY relation <> 'birth', family_id",
        )?;
        let ids = stmt
            .query_map([child], |r| r.get(0))?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(ids)
    }

    fn unions(&self, person: PersonId) -> Result<Vec<FamilyId>, StoreError> {
        let mut stmt = self.store.conn.prepare_cached(
            "SELECT id, CASE WHEN partner1 = ?1 THEN position1 ELSE position2 END AS pos
             FROM family WHERE partner1 = ?1 OR partner2 = ?1 ORDER BY pos, id",
        )?;
        let ids = stmt
            .query_map([person], |r| r.get(0))?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(ids)
    }

    fn children(&self, family: FamilyId) -> Result<Vec<PersonId>, StoreError> {
        let mut stmt = self.store.conn.prepare_cached(
            "SELECT person_id FROM family_child WHERE family_id = ?1 ORDER BY position, person_id",
        )?;
        let ids = stmt
            .query_map([family], |r| r.get(0))?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(ids)
    }

    fn ancestors(
        &mut self,
        person: PersonId,
        generations: u32,
        seen: &mut HashSet<PersonId>,
    ) -> Result<(), StoreError> {
        if !seen.insert(person) {
            return Ok(());
        }
        // Jen vlastní (první) rodina rodičů; adoptivní se ve vývodu neukazují.
        let Some(&family) = self.parent_families(person)?.first() else {
            return Ok(());
        };
        if generations == 0 {
            self.more_ancestors.insert(person);
            return Ok(());
        }
        self.add_child(family, person)?;
        let (p1, p2) = {
            let f = self.family(family)?;
            (f.partner1, f.partner2)
        };
        let parents = match self.line {
            TreeLine::All => vec![p1, p2],
            line => {
                let (want, other, fallback) = if line == TreeLine::Agnatic {
                    (Sex::Male, Sex::Female, p1)
                } else {
                    (Sex::Female, Sex::Male, p2)
                };
                let sex = |p: PersonId| self.people.get(&p).map(|r| r.sex);
                // Rodič daného pohlaví; když pohlaví chybí, otec bývá partner1, matka partner2.
                let chosen = [p1, p2]
                    .into_iter()
                    .flatten()
                    .find(|&p| sex(p) == Some(want))
                    .or(fallback.filter(|&p| sex(p) != Some(other)));
                vec![chosen]
            }
        };
        for p in parents.into_iter().flatten() {
            self.ancestors(p, generations - 1, seen)?;
        }
        Ok(())
    }

    fn descendants(
        &mut self,
        person: PersonId,
        generations: u32,
        seen: &mut HashSet<PersonId>,
    ) -> Result<(), StoreError> {
        if !seen.insert(person) {
            return Ok(());
        }
        let unions = self.unions(person)?;
        if unions.is_empty() {
            return Ok(());
        }
        if generations == 0 {
            self.more_descendants.insert(person);
            return Ok(());
        }
        for family in unions {
            self.family(family)?;
            for child in self.children(family)? {
                self.add_child(family, child)?;
                self.descendants(child, generations - 1, seen)?;
            }
        }
        Ok(())
    }
}

/// Svazek osoby k výběru ve stromu „Rodina“.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct UnionChoice {
    pub id: FamilyId,
    pub partner: Option<PersonRef>,
}

/// Strom „Rodina“: jeden svazek osoby s partnery, jejich rodiči a dětmi.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FamilyTree {
    pub graph: TreeGraph,
    /// Zobrazený svazek (žádný, když osoba nemá partnera ani děti).
    pub family: Option<FamilyId>,
    /// Všechny svazky osoby v pořadí, ve kterém je osoba má.
    pub unions: Vec<UnionChoice>,
}

impl Store {
    /// Strom „Rodina“ pro osobu: svazek `family` (nebo první svazek osoby),
    /// oba partneři, rodiče obou partnerů a děti svazku. Bez svazku jen
    /// osoba a její rodiče.
    pub fn family_tree(
        &self,
        person: PersonId,
        family: Option<FamilyId>,
    ) -> Result<Option<FamilyTree>, StoreError> {
        let mut b = Builder {
            store: self,
            people: BTreeMap::new(),
            families: BTreeMap::new(),
            more_ancestors: HashSet::new(),
            more_descendants: HashSet::new(),
            line: TreeLine::All,
        };
        b.person(person)?;
        if b.people.is_empty() {
            return Ok(None);
        }
        let all = b.unions(person)?;
        let chosen = family
            .filter(|f| all.contains(f))
            .or_else(|| all.first().copied());
        let mut unions = Vec::new();
        for &id in &all {
            let (p1, p2): (Option<PersonId>, Option<PersonId>) = self.conn.query_row(
                "SELECT partner1, partner2 FROM family WHERE id = ?1",
                [id],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )?;
            let other = if p1 == Some(person) { p2 } else { p1 };
            let partner = match other {
                Some(p) => self.person_ref(p)?,
                None => None,
            };
            unions.push(UnionChoice { id, partner });
        }
        let partners = match chosen {
            Some(f) => {
                let (p1, p2) = {
                    let fam = b.family(f)?;
                    (fam.partner1, fam.partner2)
                };
                for child in b.children(f)? {
                    b.add_child(f, child)?;
                }
                [p1, p2].into_iter().flatten().collect()
            }
            None => vec![person],
        };
        for p in partners {
            if let Some(&pf) = b.parent_families(p)?.first() {
                b.add_child(pf, p)?;
            }
        }
        Ok(Some(FamilyTree {
            graph: TreeGraph {
                root: person,
                people: b.people.into_values().collect(),
                families: b.families.into_values().collect(),
                more_ancestors: Vec::new(),
                more_descendants: Vec::new(),
            },
            family: chosen,
            unions,
        }))
    }

    /// Výřez rodokmenu kolem osoby: `up` generací předků a `down` generací potomků
    /// (u sourozenců také `down` generací).
    pub fn tree_graph(
        &self,
        root: PersonId,
        up: u32,
        down: u32,
        options: &TreeOptions,
    ) -> Result<Option<TreeGraph>, StoreError> {
        let mut b = Builder {
            store: self,
            people: BTreeMap::new(),
            families: BTreeMap::new(),
            more_ancestors: HashSet::new(),
            more_descendants: HashSet::new(),
            line: options.line,
        };
        b.person(root)?;
        if b.people.is_empty() {
            return Ok(None);
        }
        b.ancestors(root, up, &mut HashSet::new())?;
        let mut seen = HashSet::new();
        b.descendants(root, down, &mut seen)?;
        if options.siblings
            && let Some(&family) = b.parent_families(root)?.first()
        {
            for sibling in b.children(family)? {
                if sibling != root {
                    b.add_child(family, sibling)?;
                    b.descendants(sibling, down, &mut seen)?;
                }
            }
        }
        let mut more_ancestors: Vec<_> = b.more_ancestors.into_iter().collect();
        let mut more_descendants: Vec<_> = b.more_descendants.into_iter().collect();
        more_ancestors.sort_unstable();
        more_descendants.sort_unstable();
        Ok(Some(TreeGraph {
            root,
            people: b.people.into_values().collect(),
            families: b.families.into_values().collect(),
            more_ancestors,
            more_descendants,
        }))
    }
}

//! Kniha rodu: životopisy osoby a jejích potomků po generacích v jednom PDF.
//! Osoby mají čísla podle d'Abovilla (1, 1.2, 1.2.3 …); u dětí v textu rodiče
//! stojí odkaz na jejich číslo, takže se v knize dá listovat po rodech.

use std::collections::{HashMap, HashSet};

use serde::{Deserialize, Serialize};

use super::{Biography, BiographyOptions};
use crate::calendar::doc::{Block, Column, PdfDocument};
use crate::model::PersonId;
use crate::store::{Store, StoreError};

/// Nastavení knihy rodu (a PDF životopisu jedné osoby, kde `generations` = 1).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct BookOptions {
    /// Název na první straně; prázdný = podle výchozí osoby.
    pub title: String,
    /// Počet generací včetně výchozí osoby (1 = jen ona).
    pub generations: u32,
    /// Portrét a další fotografie osob.
    pub photos: bool,
    /// Tabulka časové osy u každé osoby.
    pub timeline: bool,
    #[serde(flatten)]
    pub biography: BiographyOptions,
}

impl Default for BookOptions {
    fn default() -> Self {
        Self {
            title: String::new(),
            generations: 10,
            photos: true,
            timeline: false,
            biography: BiographyOptions::default(),
        }
    }
}

/// Nejvýše tolik dalších fotek u jedné osoby (kromě portrétu).
const MAX_PHOTOS: usize = 8;

impl Store {
    /// Potomci osoby po generacích s čísly d'Abovilla; každá osoba jen jednou
    /// (při sňatcích mezi příbuznými se nezopakuje).
    pub fn book_people(
        &self,
        root: PersonId,
        generations: u32,
    ) -> Result<Vec<Vec<(PersonId, String)>>, StoreError> {
        let mut seen = HashSet::from([root]);
        let mut levels = vec![vec![(root, "1".to_string())]];
        while (levels.len() as u32) < generations.max(1) {
            let mut next = Vec::new();
            for (id, number) in levels.last().into_iter().flatten() {
                let Some(card) = self.person_card(*id)? else {
                    continue;
                };
                let mut i = 0;
                for u in &card.unions {
                    for c in &u.children {
                        i += 1;
                        if seen.insert(c.id) {
                            next.push((c.id, format!("{number}.{i}")));
                        }
                    }
                }
            }
            if next.is_empty() {
                break;
            }
            levels.push(next);
        }
        Ok(levels)
    }

    /// Počet osob v knize rodu (pro okno před vytvořením).
    pub fn book_count(&self, root: PersonId, generations: u32) -> Result<usize, StoreError> {
        Ok(self
            .book_people(root, generations)?
            .iter()
            .map(Vec::len)
            .sum())
    }

    /// Kniha rodu jako dokument k vytištění (obrázky jsou odkazy `media:ID`).
    pub fn family_book(
        &self,
        root: PersonId,
        options: &BookOptions,
    ) -> Result<Option<PdfDocument>, StoreError> {
        let Some(root_ref) = self.person_ref(root)? else {
            return Ok(None);
        };
        let levels = self.book_people(root, options.generations)?;
        let single = levels.iter().map(Vec::len).sum::<usize>() == 1;
        let refs: HashMap<PersonId, String> = if single {
            HashMap::new()
        } else {
            levels.iter().flatten().cloned().collect()
        };
        let mut blocks = Vec::new();
        for (g, level) in levels.iter().enumerate() {
            if !single {
                if g > 0 {
                    blocks.push(Block::PageBreak);
                }
                blocks.push(Block::Heading {
                    text: tr!("bio.generation", n = g + 1),
                });
            }
            for (id, number) in level {
                let Some(bio) = self.biography_with_refs(*id, &options.biography, &refs)? else {
                    continue;
                };
                person_blocks(
                    &bio,
                    (!single).then_some(number.as_str()),
                    options,
                    &mut blocks,
                );
            }
        }
        let title = match options.title.trim() {
            "" if single => super::with_years(&root_ref),
            "" => tr!("bio.book_title", name = root_ref.name),
            t => t.to_string(),
        };
        let count = refs.len().max(1);
        let subtitle = if single {
            tr!("bio.biography_subtitle")
        } else {
            tr!("bio.book_subtitle", n = count, generations = levels.len())
        };
        Ok(Some(PdfDocument {
            title,
            subtitle,
            landscape: false,
            blocks,
        }))
    }
}

fn person_blocks(
    bio: &Biography,
    number: Option<&str>,
    options: &BookOptions,
    blocks: &mut Vec<Block>,
) {
    let heading = match number {
        Some(n) => format!("{n}  {}", bio.title),
        None => bio.title.clone(),
    };
    if number.is_some() {
        blocks.push(Block::Heading { text: heading });
    }
    if options.photos
        && let Some(p) = bio.portrait
    {
        blocks.push(Block::Photos {
            media: vec![p],
            size: 130.0,
        });
    }
    for p in &bio.paragraphs {
        blocks.push(Block::Text { text: p.clone() });
        blocks.push(Block::Gap);
    }
    if options.photos && !bio.photos.is_empty() {
        blocks.push(Block::Photos {
            media: bio.photos.iter().take(MAX_PHOTOS).copied().collect(),
            size: 110.0,
        });
    }
    if options.timeline && !bio.timeline.is_empty() {
        blocks.push(Block::Table {
            columns: vec![
                Column {
                    title: tr!("bio.col.date"),
                    width: 1.3,
                    right: false,
                },
                Column {
                    title: tr!("bio.col.age"),
                    width: 0.5,
                    right: true,
                },
                Column {
                    title: tr!("bio.col.event"),
                    width: 2.6,
                    right: false,
                },
                Column {
                    title: tr!("bio.col.detail"),
                    width: 2.6,
                    right: false,
                },
            ],
            rows: bio
                .timeline
                .iter()
                .map(|t| {
                    vec![
                        t.date.clone(),
                        t.age.map(|a| a.to_string()).unwrap_or_default(),
                        t.text.clone(),
                        t.detail.clone(),
                    ]
                })
                .collect(),
        });
    }
    if !bio.sources.is_empty() {
        blocks.push(Block::Note {
            text: tr!("bio.sources"),
        });
        for s in &bio.sources {
            let text = if s.url.is_empty() {
                format!("[{}] {}", s.number, s.text)
            } else {
                format!("[{}] {} – {}", s.number, s.text, s.url)
            };
            blocks.push(Block::Note { text });
        }
    }
    blocks.push(Block::Gap);
}

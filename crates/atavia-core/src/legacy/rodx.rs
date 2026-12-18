//! Čtení XML formátu `project.rodx` (Ancestry 1.0.21 a novější).

use quick_xml::events::Event;
use quick_xml::{Reader, XmlVersion};

use super::extended;
use super::text::clean;
use super::{
    LegacyError, LegacyGeneral, LegacyGroup, LegacyLineShape, LegacyMedia, LegacyMediaKind,
    LegacyPartnership, LegacyPeriod, LegacyPerson, LegacyTree, LegacyView, LegacyViewBox,
    LegacyViewComment, LegacyViewLine,
};

/// Jednoduchý prvek XML (bez jmenných prostorů, stačí pro tento formát).
#[derive(Debug, Default)]
pub(super) struct Node {
    pub(super) name: String,
    attrs: Vec<(String, String)>,
    pub(super) text: String,
    children: Vec<Node>,
}

impl Node {
    pub(super) fn child(&self, name: &str) -> Option<&Node> {
        self.children.iter().find(|c| c.name == name)
    }

    pub(super) fn children<'a>(&'a self, name: &'a str) -> impl Iterator<Item = &'a Node> + 'a {
        self.children.iter().filter(move |c| c.name == name)
    }

    /// Text podřízeného prvku, prázdný řetězec když chybí.
    pub(super) fn s(&self, name: &str) -> String {
        self.child(name)
            .map(|c| clean(c.text.trim_end_matches(['\r', '\n'])))
            .unwrap_or_default()
    }

    pub(super) fn i(&self, name: &str) -> Option<i64> {
        self.child(name).and_then(|c| c.text.trim().parse().ok())
    }

    pub(super) fn b(&self, name: &str) -> bool {
        self.child(name).is_some_and(|c| is_true(&c.text))
    }

    pub(super) fn attr_bool(&self, name: &str) -> bool {
        self.attrs.iter().any(|(k, v)| k == name && is_true(v))
    }

    pub(super) fn attr(&self, name: &str) -> Option<&str> {
        self.attrs
            .iter()
            .find(|(k, _)| k == name)
            .map(|(_, v)| v.as_str())
    }

    pub(super) fn attr_i(&self, name: &str) -> Option<i64> {
        self.attrs
            .iter()
            .find(|(k, _)| k == name)
            .and_then(|(_, v)| v.trim().parse().ok())
    }

    /// Řádky textu (`<TextLine>`).
    pub(super) fn lines(&self, name: &str) -> Vec<String> {
        self.child(name)
            .map(|c| c.children("TextLine").map(|l| clean(&l.text)).collect())
            .unwrap_or_default()
    }
}

/// Logická hodnota: Ancestry 1 píše `true`, program Ncestry `True`.
fn is_true(s: &str) -> bool {
    let s = s.trim();
    s == "1" || s.eq_ignore_ascii_case("true")
}

fn parse_dom(xml: &str) -> Result<Node, LegacyError> {
    let mut reader = Reader::from_str(xml);
    let mut stack: Vec<Node> = vec![Node::default()];
    let err = |e: &dyn std::fmt::Display| LegacyError::Xml(e.to_string());
    loop {
        match reader.read_event().map_err(|e| err(&e))? {
            Event::Start(e) => {
                let mut node = Node {
                    name: e.name().as_ref().to_string(),
                    ..Default::default()
                };
                for a in e.attributes().flatten() {
                    let key = a.key.as_ref().to_string();
                    let value = a
                        .normalized_value(XmlVersion::Implicit1_0)
                        .map_err(|e| err(&e))?
                        .into_owned();
                    node.attrs.push((key, value));
                }
                stack.push(node);
            }
            Event::Empty(e) => {
                let mut node = Node {
                    name: e.name().as_ref().to_string(),
                    ..Default::default()
                };
                for a in e.attributes().flatten() {
                    let key = a.key.as_ref().to_string();
                    let value = a
                        .normalized_value(XmlVersion::Implicit1_0)
                        .map_err(|e| err(&e))?
                        .into_owned();
                    node.attrs.push((key, value));
                }
                stack.last_mut().expect("kořen").children.push(node);
            }
            Event::Text(t) => {
                let text = t.xml10_content();
                stack.last_mut().expect("kořen").text.push_str(&text);
            }
            Event::GeneralRef(r) => {
                let resolved = if r.is_char_ref() {
                    r.resolve_char_ref()
                        .ok()
                        .flatten()
                        .map(String::from)
                        .unwrap_or_default()
                } else {
                    match r.into_inner().as_ref() {
                        "amp" => "&",
                        "lt" => "<",
                        "gt" => ">",
                        "quot" => "\"",
                        "apos" => "'",
                        _ => "",
                    }
                    .to_string()
                };
                stack.last_mut().expect("kořen").text.push_str(&resolved);
            }
            Event::CData(c) => {
                stack
                    .last_mut()
                    .expect("kořen")
                    .text
                    .push_str(&c.xml10_content());
            }
            Event::End(_) => {
                let node = stack.pop().expect("otevřený prvek");
                match stack.last_mut() {
                    Some(parent) => parent.children.push(node),
                    None => return Err(LegacyError::Xml("nečekaný konec prvku".into())),
                }
            }
            Event::Eof => break,
            _ => {}
        }
    }
    let mut root = stack
        .pop()
        .ok_or_else(|| LegacyError::Xml("prázdný dokument".into()))?;
    if !stack.is_empty() {
        return Err(LegacyError::Xml("neuzavřené prvky".into()));
    }
    root.children
        .drain(..)
        .find(|c| c.name == "Ancestry")
        .ok_or_else(|| LegacyError::Xml("chybí kořenový prvek <Ancestry>".into()))
}

fn period(node: &Node) -> LegacyPeriod {
    LegacyPeriod {
        text: node.s("Text"),
        from: node.s("From"),
        to: node.s("To"),
        primary: node.attr_bool("Primary"),
        coords: extended::coords_of(node),
    }
}

fn media(node: &Node, kind: LegacyMediaKind) -> Option<LegacyMedia> {
    let link = node.s("PathIfLinked");
    Some(LegacyMedia {
        kind,
        number: node.i("IDNumber")?,
        name: node.s("Name"),
        year: node.s("Year"),
        comment: node.lines("Comment"),
        file_type: match kind {
            LegacyMediaKind::File => node.s("Type"),
            _ => "jpg".into(),
        },
        linked_path: (!link.is_empty()).then_some(link),
        data: None,
        archive_path: None,
    })
}

fn person(node: &Node) -> Option<LegacyPerson> {
    let birth = node.child("Birth");
    let death = node.child("Death");
    let get = |n: Option<&Node>, name: &str| n.map(|n| n.s(name)).unwrap_or_default();
    let numbers = |list: &str, item: &str| -> Vec<i64> {
        node.child(list)
            .map(|l| {
                l.children(item)
                    .filter_map(|c| c.text.trim().parse().ok())
                    .collect()
            })
            .unwrap_or_default()
    };
    let head_link = node.s("HeadFileIfLinked");
    Some(LegacyPerson {
        number: node.i("Number")?,
        id: node.s("ID"),
        first_name: node.s("FirstName"),
        last_name: node.s("LastName"),
        birth_name: node.s("BirthName"),
        male: !extended::is_female(&node.s("Gender")),
        prefix: node.s("Prefix"),
        suffix: node.s("Suffix"),
        locked: node.b("Locked"),
        living: node.b("IsLiving"),
        birth_date: get(birth, "Date"),
        birth_place: get(birth, "Place"),
        death_date: get(death, "Date"),
        death_place: get(death, "Place"),
        burial_place: get(death, "BurialPlace"),
        death_cause: get(death, "Cause"),
        head: None,
        head_link: (node.b("Head") && !head_link.is_empty()).then_some(head_link),
        father: node.i("Father"),
        mother: node.i("Mother"),
        residences: node.children("Residence").map(period).collect(),
        occupations: node.children("Occupation").map(period).collect(),
        educations: node.children("Education").map(period).collect(),
        religion: node.s("Religion"),
        christening: node.s("Christening"),
        godparent1: node.s("Godparent1"),
        godparent2: node.s("Godparent2"),
        nationality: node.s("Nationality"),
        citizenship: node.s("Citizenship"),
        emails: [node.s("Email1"), node.s("Email2")],
        phones: [node.s("Phone1"), node.s("Phone2")],
        webs: [node.s("WWW1"), node.s("WWW2")],
        insert_date: node.s("InsertDate"),
        last_change: node.s("LastChange"),
        user: [
            node.s("User1"),
            node.s("User2"),
            node.s("User3"),
            node.s("User4"),
            node.s("User5"),
        ],
        additional_text: node.lines("AdditionalText"),
        registry_text: node.lines("RegistryText"),
        photos: numbers("Photos", "PhotoNumber"),
        documents: numbers("Documents", "DocumentNumber"),
        files: numbers("Files", "FileNumber"),
        birth_coords: birth
            .and_then(extended::coords_of)
            .or_else(|| extended::coords_in(node, &["BirthGPS", "GPS"])),
        death_coords: death
            .and_then(extended::coords_of)
            .or_else(|| extended::coords_in(node, &["DeathGPS"])),
        burial_coords: death
            .and_then(|d| extended::coords_in(d, &["BurialGPS"]))
            .or_else(|| extended::coords_in(node, &["BurialGPS"])),
        portrait_path: extended::portrait_path(node),
    })
}

/// Rozebere obsah `project.rodx`. Vrací rodokmen a seznam osob, které mají mít
/// portrét uložený v archivu (`Head` = true bez odkazu).
pub(super) fn parse(xml: &str) -> Result<(LegacyTree, Vec<i64>), LegacyError> {
    let root = parse_dom(xml)?;
    let mut tree = LegacyTree {
        format: "rodx",
        ..Default::default()
    };

    if let Some(v) = root.child("Version") {
        tree.saved_by = format!(
            "{}.{}.{}.{}",
            v.i("MajorVersion").unwrap_or(0),
            v.i("MinorVersion").unwrap_or(0),
            v.i("Release").unwrap_or(0),
            v.i("Build").unwrap_or(0)
        );
    }
    if let Some(g) = root.child("General") {
        let users = g.child("UserDefined");
        let label = |n: &str| users.map(|u| u.s(n)).unwrap_or_default();
        tree.general = LegacyGeneral {
            name: g.s("Name"),
            author: g.s("Author"),
            created: g.s("Created"),
            coworkers: g.s("CoWorkers"),
            user_labels: [
                label("User1"),
                label("User2"),
                label("User3"),
                label("User4"),
                label("User5"),
            ],
            additional_info: g.lines("AdditionalInformation"),
            active_person: g.i("ActivePerson"),
        };
    }
    let mut extended_links = Vec::new();
    for (list, item, kind) in [
        ("Photos", "Photo", LegacyMediaKind::Photo),
        ("Documents", "Document", LegacyMediaKind::Document),
        ("Files", "File", LegacyMediaKind::File),
    ] {
        if let Some(l) = root.child(list) {
            tree.media
                .extend(l.children(item).filter_map(|n| media(n, kind)));
            extended_links.extend(extended::media(&mut tree, l.children(item), kind));
        }
    }
    if let Some(groups) = root.child("Groups") {
        for g in groups.children("Group") {
            let members = g
                .child("Members")
                .map(|m| {
                    m.children("MemberNumber")
                        .filter_map(|c| c.text.trim().parse().ok())
                        .collect()
                })
                .unwrap_or_default();
            tree.groups.push(LegacyGroup {
                name: g.s("Name"),
                members,
            });
        }
    }
    let mut heads = Vec::new();
    if let Some(people) = root.child("People") {
        for p in people.children("Person") {
            match person(p) {
                Some(person) => {
                    if p.b("Head") && person.head_link.is_none() {
                        heads.push(person.number);
                    }
                    tree.people.push(person);
                }
                None => tree.warnings.push(tr!("legacy.person_without_number")),
            }
        }
    }
    extended::link_media(&mut tree, extended_links);
    if let Some(ps) = root.child("Partnerships") {
        for p in ps.children("Partnership") {
            let (Some(partner1), Some(partner2)) = (p.i("Partner1"), p.i("Partner2")) else {
                tree.warnings.push(tr!("legacy.union_without_partners"));
                continue;
            };
            tree.partnerships.push(LegacyPartnership {
                partner1,
                partner2,
                order1: p.i("Tag1").unwrap_or(0),
                order2: p.i("Tag2").unwrap_or(0),
                kind: p.i("Type").unwrap_or(0).clamp(0, 2) as u8,
                wedding_date: p.s("WeddingDate"),
                wedding_place: p.s("WeddingPlace"),
                priest: p.s("Priest"),
                witnesses: p.s("Witnesses"),
                divorce_date: p.s("DivorceDate"),
                wedding_coords: extended::coords_in(p, &["WeddingGPS", "GPS"]),
            });
            extended::partnership_kind(p, tree.partnerships.last_mut().expect("právě přidaný"));
        }
    }
    if let Some(trees) = root.child("Trees") {
        for t in trees.children("Tree") {
            let Some(entities) = t.child("Entities") else {
                continue;
            };
            let mut view = LegacyView {
                name: t.s("Name"),
                ..Default::default()
            };
            for e in entities.children("EntityPerson") {
                let (Some(person), Some(x), Some(y)) =
                    (e.i("Person"), e.attr_i("X"), e.attr_i("Y"))
                else {
                    continue;
                };
                let font = e.child("Font");
                view.boxes.push(LegacyViewBox {
                    id: e.i("ID"),
                    person,
                    x,
                    y,
                    background: e.i("Background"),
                    border: e.i("Border"),
                    font_color: font.and_then(|f| f.i("Color")),
                    bold: font.is_some_and(|f| f.b("Bold")),
                    italic: font.is_some_and(|f| f.b("Italic")),
                });
            }
            for e in entities.children("EntityComment") {
                let (Some(x), Some(y)) = (e.attr_i("X"), e.attr_i("Y")) else {
                    continue;
                };
                view.comments.push(LegacyViewComment {
                    id: e.i("ID"),
                    lines: e.lines("Lines"),
                    x,
                    y,
                    background: e.i("Background"),
                });
            }
            for (tag, shape) in [
                ("EntityLine", LegacyLineShape::Straight),
                ("EntityBrokenLine", LegacyLineShape::Elbow),
                ("EntityDoubleBrokenLine", LegacyLineShape::DoubleVertical),
            ] {
                for e in entities.children(tag) {
                    let (Some(entity1), Some(entity2)) = (e.i("Entity1"), e.i("Entity2")) else {
                        continue;
                    };
                    let shape = match (shape, e.i("Type")) {
                        (LegacyLineShape::DoubleVertical, Some(1)) => {
                            LegacyLineShape::DoubleHorizontal
                        }
                        (s, _) => s,
                    };
                    view.lines.push(LegacyViewLine {
                        shape,
                        entity1,
                        entity2,
                        color: e.i("Color"),
                        at: e.i("Break").filter(|&b| b >= 0),
                    });
                }
            }
            tree.views.push(view);
        }
    }
    Ok((tree, heads))
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<Ancestry><Version><MajorVersion>1</MajorVersion><MinorVersion>0</MinorVersion><Release>21</Release><Build>86</Build></Version>
<General><Name>Novákovi</Name><UserDefined><User1>Přezdívka</User1><User2/><User3/><User4/><User5/></UserDefined><ActivePerson>2</ActivePerson></General>
<Photos><Photo><IDNumber>0</IDNumber><Name>Svatba (s konìm)</Name><Year>1920</Year><Comment><TextLine>první</TextLine></Comment></Photo></Photos>
<Documents/><Files/>
<Groups><Group><Name>Přímá linie</Name><Members><MemberNumber>1</MemberNumber><MemberNumber>2</MemberNumber></Members></Group></Groups>
<People>
<Person><Number>1</Number><ID>1</ID><FirstName>Jan</FirstName><LastName>Novák</LastName><Gender>M</Gender><Locked>false</Locked><IsLiving>false</IsLiving>
<Birth><Date>12.3.1890</Date><Place>Brno</Place></Birth><Death><Date>okolo 1950</Date><BurialPlace>Brno</BurialPlace></Death><Head>true</Head>
<Residence Primary="true"><Text>Brno</Text><From>1890</From></Residence><Occupation><Text>pekař</Text></Occupation>
<InsertDate>1.1.2005 10:00:00</InsertDate><LastChange>1.1.2005 10:00:00</LastChange>
<AdditionalText><TextLine>řádek 1</TextLine><TextLine>a &amp; b</TextLine></AdditionalText><Photos><PhotoNumber>0</PhotoNumber></Photos></Person>
<Person><Number>2</Number><ID>2</ID><FirstName>Marie</FirstName><LastName>Nováková</LastName><BirthName>Dvořáková</BirthName><Gender>F</Gender><Locked>true</Locked><IsLiving>true</IsLiving><Head>false</Head><InsertDate/><LastChange/></Person>
<Person><Number>3</Number><ID>3</ID><FirstName>Petr</FirstName><Gender>M</Gender><Locked>false</Locked><IsLiving>true</IsLiving><Head>false</Head><Father>1</Father><Mother>2</Mother><InsertDate/><LastChange/></Person>
</People>
<Partnerships><Partnership><Partner1>1</Partner1><Partner2>2</Partner2><Tag1>0</Tag1><Tag2>0</Tag2><Type>1</Type><WeddingDate>5.5.1915</WeddingDate><WeddingPlace>Brno</WeddingPlace></Partnership></Partnerships>
<Trees/></Ancestry>"#;

    #[test]
    fn parses_sample() {
        let (tree, heads) = parse(SAMPLE).unwrap();
        assert_eq!(tree.saved_by, "1.0.21.86");
        assert_eq!(tree.general.name, "Novákovi");
        assert_eq!(tree.general.user_labels[0], "Přezdívka");
        assert_eq!(tree.general.active_person, Some(2));
        assert_eq!(tree.media.len(), 1);
        assert_eq!(tree.media[0].name, "Svatba (s koněm)");
        assert_eq!(tree.media[0].comment, vec!["první"]);
        assert_eq!(tree.groups[0].members, vec![1, 2]);
        assert_eq!(tree.people.len(), 3);
        let jan = &tree.people[0];
        assert!(jan.male && !jan.living);
        assert_eq!(jan.birth_place, "Brno");
        assert_eq!(jan.death_date, "okolo 1950");
        assert_eq!(
            jan.residences[0],
            LegacyPeriod {
                text: "Brno".into(),
                from: "1890".into(),
                to: String::new(),
                primary: true,
                coords: None,
            }
        );
        assert_eq!(jan.additional_text, vec!["řádek 1", "a & b"]);
        assert_eq!(jan.photos, vec![0]);
        assert_eq!(heads, vec![1]);
        assert!(!tree.people[1].male && tree.people[1].locked);
        assert_eq!(tree.people[2].father, Some(1));
        assert_eq!(tree.partnerships[0].kind, 1);
        assert_eq!(tree.partnerships[0].wedding_place, "Brno");
    }
}

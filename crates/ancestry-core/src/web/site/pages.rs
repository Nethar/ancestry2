//! Stránky webu.

use std::collections::{BTreeMap, HashSet};
use std::fmt::Write;

use crate::card::{CardEvent, PersonRef};
use crate::model::{NameKind, PersonId, Sex};
use crate::web::data::{cmp_cs, initial_cs};

use super::html::*;
use super::model::{Model, Person, point};
use super::stats::age;
use super::{SiteFile, SiteOptions, stats};

const STYLE: &str = include_str!("assets/style.css");
const SCRIPT: &str = include_str!("assets/app.js");

/// Cesta k souboru média na webu.
pub(crate) fn media_file(m: &Model, id: i64) -> String {
    format!(
        "media/{id}.{}",
        m.exts.get(&id).map(String::as_str).unwrap_or("bin")
    )
}

fn is_image(m: &Model, id: i64) -> bool {
    matches!(
        m.exts.get(&id).map(String::as_str),
        Some("jpg" | "png" | "gif" | "webp" | "svg" | "bmp" | "avif")
    )
}

struct Ctx<'a> {
    m: &'a Model,
    o: &'a SiteOptions,
    nav: Vec<NavItem>,
}

impl Ctx<'_> {
    fn page(&self, path: &str, current: &str, title: &str, class: &str, content: &str) -> SiteFile {
        SiteFile {
            path: path.into(),
            data: page(self.o, &self.nav, current, title, class, content).into_bytes(),
        }
    }

    fn media_of(&self, kind: &str) -> Vec<&super::model::Media> {
        self.m
            .media
            .values()
            .filter(|x| {
                x.info.kind == kind
                    || (kind == "file" && !matches!(x.info.kind.as_str(), "photo" | "document"))
            })
            .collect()
    }

    fn portrait(&self, p: &PersonRef, class: &str) -> String {
        match p.portrait.filter(|id| self.m.portraits.contains(id)) {
            Some(id) => format!(
                r#"<img class="{class}" src="{}" alt="" loading="lazy">"#,
                media_file(self.m, id)
            ),
            None => format!(
                r#"<span class="{class} none {}" aria-hidden="true"></span>"#,
                sex_class(p.sex)
            ),
        }
    }
}

/// Počet stránek webu (bez jejich sestavení, pro souhrn v okně exportu).
pub(crate) fn page_count(m: &Model, o: &SiteOptions) -> usize {
    // úvod, seznam osob a hledání + vybrané části + stránky osob, svazků a médií
    3 + navigation(m, o).len() - 1 + m.people.len() + m.families.len() + m.media.len()
}

fn navigation(m: &Model, o: &SiteOptions) -> Vec<NavItem> {
    let s = &o.sections;
    let mut nav = vec![NavItem {
        href: "osoby.html",
        label: "Osoby",
    }];
    let has_media = |k: &str| {
        m.media.values().any(|x| {
            x.info.kind == k
                || (k == "file" && !matches!(x.info.kind.as_str(), "photo" | "document"))
        })
    };
    let hierarchy = s.hierarchy && !m.people.is_empty();
    for (on, href, label) in [
        (hierarchy, "rody.html", "Rody"),
        (s.table, "tabulka.html", "Tabulka"),
        (s.tree && !m.people.is_empty(), "strom.html", "Strom"),
        (s.places, "mista.html", "Místa"),
        (
            s.photos && has_media("photo"),
            "fotografie.html",
            "Fotografie",
        ),
        (
            s.documents && has_media("document"),
            "dokumenty.html",
            "Dokumenty",
        ),
        (s.files && has_media("file"), "soubory.html", "Soubory"),
        (s.statistics, "statistika.html", "Statistika"),
    ] {
        if on {
            nav.push(NavItem { href, label });
        }
    }
    nav
}

pub(crate) fn render(m: &Model, o: &SiteOptions) -> Vec<SiteFile> {
    let nav = navigation(m, o);
    let c = Ctx { m, o, nav };
    let mut files = vec![
        SiteFile {
            path: "assets/style.css".into(),
            data: STYLE.as_bytes().to_vec(),
        },
        SiteFile {
            path: "assets/app.js".into(),
            data: SCRIPT.as_bytes().to_vec(),
        },
        SiteFile {
            path: "assets/data.js".into(),
            data: data_js(&c).into_bytes(),
        },
        index(&c),
        list(&c),
        search_page(&c),
    ];
    let enabled = |h: &str| c.nav.iter().any(|n| n.href == h);
    if enabled("rody.html") {
        files.push(hierarchy_page(&c));
    }
    if enabled("tabulka.html") {
        files.push(table(&c));
    }
    if enabled("strom.html") {
        files.push(tree_page(&c));
    }
    if enabled("mista.html") {
        files.push(places(&c));
    }
    if enabled("statistika.html") {
        files.push(c.page(
            "statistika.html",
            "statistika.html",
            "Statistika",
            "stats",
            &stats::render(m),
        ));
    }
    for (kind, href, title) in [
        ("photo", "fotografie.html", "Fotografie"),
        ("document", "dokumenty.html", "Dokumenty"),
        ("file", "soubory.html", "Soubory a doklady"),
    ] {
        if enabled(href) {
            files.push(gallery(&c, kind, href, title));
        }
    }
    for (i, p) in m.people.iter().enumerate() {
        files.push(person_page(&c, p, i));
    }
    for f in m.families.values() {
        files.push(family_page(&c, f));
    }
    for item in m.media.values() {
        files.push(media_page(&c, item));
    }
    files
}

// ── data pro hledání a strom ──

fn js_str(s: &str) -> String {
    serde_json::to_string(s).unwrap_or_else(|_| "\"\"".into())
}

/// `assets/data.js`: osoby a rodiny pro hledání a interaktivní strom.
fn data_js(c: &Ctx) -> String {
    let mut s = String::from("window.ANCESTRY={main:");
    let main =
        c.o.main_person
            .filter(|id| c.m.index.contains_key(id))
            .or_else(|| c.m.people.first().map(|p| p.id()));
    let _ = write!(
        s,
        "{}",
        main.map(|i| i.to_string()).unwrap_or("null".into())
    );
    s.push_str(",people:[\n");
    for p in &c.m.people {
        let r = &p.card.person;
        // další jména pro hledání (rodné příjmení, jiná jména)
        let mut keys: Vec<String> = p
            .card
            .names
            .iter()
            .map(|n| format!("{} {}", n.given, n.surname))
            .collect();
        keys.retain(|k| k.trim() != r.name.trim() && !k.trim().is_empty());
        let img = r
            .portrait
            .filter(|id| c.m.portraits.contains(id))
            .map(|id| media_file(c.m, id))
            .unwrap_or_default();
        let _ = writeln!(
            s,
            "[{},{},{},{},{},{}],",
            p.id(),
            js_str(&r.name),
            js_str(&ref_years(r)),
            js_str(sex_class(r.sex)),
            js_str(&img),
            js_str(&keys.join(" ")),
        );
    }
    s.push_str("],families:[\n");
    for f in c.m.families.values() {
        let ids = |v: &[PersonId]| {
            v.iter()
                .map(|i| i.to_string())
                .collect::<Vec<_>>()
                .join(",")
        };
        let _ = writeln!(
            s,
            "[{},[{}],[{}]],",
            f.id,
            ids(&f.partners),
            ids(&f.children)
        );
    }
    s.push_str("]};\n");
    s
}

// ── úvod ──

fn index(c: &Ctx) -> SiteFile {
    let m = c.m;
    let mut s = format!(r#"<section class="hero"><h1>{}</h1>"#, h(&c.o.title));
    if !c.o.intro.trim().is_empty() {
        s.push_str(&paragraphs(&c.o.intro));
    }
    let living = m.people.iter().filter(|p| p.living).count();
    let _ = write!(
        s,
        r#"<p class="lead">{} osob{}, {} svazků{}</p>"#,
        m.people.len(),
        if living > 0 {
            format!(" ({living} žijících)")
        } else {
            String::new()
        },
        m.families.len(),
        if m.media.is_empty() {
            String::new()
        } else {
            format!(", {} fotografií a dokumentů", m.media.len())
        }
    );
    s.push_str(r#"<form class="big-search" action="hledani.html"><input type="search" name="q" placeholder="Hledat osobu podle jména…" aria-label="Hledat osobu"><button>Hledat</button></form></section>"#);

    if let Some(main) = c.o.main_person.and_then(|id| m.person(id)) {
        let _ = write!(
            s,
            r#"<section class="card main-person">{}<div><p class="kicker">Hlavní osoba</p><h2>{}</h2>{}</div></section>"#,
            c.portrait(&main.card.person, "portrait"),
            person_link(&main.card.person),
            if c.nav.iter().any(|n| n.href == "strom.html") {
                format!(
                    r#"<p><a class="button" href="strom.html#{}">Zobrazit ve stromu</a></p>"#,
                    main.id()
                )
            } else {
                String::new()
            }
        );
    }

    s.push_str(r#"<div class="tiles">"#);
    let descriptions = [
        ("osoby.html", "Abecední seznam všech osob podle příjmení"),
        ("rody.html", "Potomci po generacích"),
        ("tabulka.html", "Přehledná tabulka s řazením a filtrem"),
        ("strom.html", "Interaktivní strom předků a potomků"),
        ("mista.html", "Kde se předkové narodili, žili a zemřeli"),
        ("fotografie.html", "Fotografie z rodinného archivu"),
        ("dokumenty.html", "Dokumenty a matriční záznamy"),
        ("soubory.html", "Osobní doklady a další soubory"),
        ("statistika.html", "Délka života, jména, měsíce narození …"),
    ];
    for n in &c.nav {
        let d = descriptions
            .iter()
            .find(|d| d.0 == n.href)
            .map(|d| d.1)
            .unwrap_or("");
        let _ = write!(
            s,
            r#"<a class="tile" href="{}"><strong>{}</strong><span>{}</span></a>"#,
            n.href, n.label, d
        );
    }
    s.push_str("</div>");

    // nejčastější příjmení jako rychlý rozcestník
    let mut surnames: BTreeMap<String, usize> = BTreeMap::new();
    for p in &m.people {
        let sn = p.surname().trim();
        if !sn.is_empty() {
            *surnames.entry(sn.to_string()).or_default() += 1;
        }
    }
    let mut top: Vec<_> = surnames.into_iter().collect();
    top.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| cmp_cs(&a.0, &b.0)));
    top.truncate(24);
    top.sort_by(|a, b| cmp_cs(&a.0, &b.0));
    if !top.is_empty() {
        s.push_str(r#"<section class="card"><h2>Příjmení</h2><p class="cloud">"#);
        for (n, count) in top {
            let _ = write!(
                s,
                r#"<a href="osoby.html#{}">{}</a> <span class="years">{count}</span> "#,
                h(&surname_anchor(&n)),
                h(&n)
            );
        }
        s.push_str("</p></section>");
    }
    c.page("index.html", "index.html", "", "home", &s)
}

fn surname_anchor(s: &str) -> String {
    let a: String = s
        .trim()
        .to_lowercase()
        .chars()
        .map(|c| if c.is_alphanumeric() { c } else { '-' })
        .collect();
    format!("p-{a}")
}

// ── abecední seznam ──

fn list(c: &Ctx) -> SiteFile {
    let mut s = String::from(
        r##"<h1>Osoby podle příjmení</h1><input class="filter" type="search" placeholder="Filtrovat seznam…" aria-label="Filtrovat seznam" data-filter="#seznam li">"##,
    );
    // rejstřík písmen
    let mut letters: Vec<String> = Vec::new();
    for p in &c.m.people {
        let l = initial_cs(p.surname());
        if letters.last() != Some(&l) {
            letters.push(l);
        }
    }
    s.push_str(r#"<nav class="letters">"#);
    for l in &letters {
        let _ = write!(s, r##"<a href="#l-{0}">{0}</a>"##, h(l));
    }
    s.push_str(r#"</nav><div id="seznam" class="columns">"#);
    let mut letter = String::new();
    let mut surname: Option<String> = None;
    for p in &c.m.people {
        let l = initial_cs(p.surname());
        if l != letter {
            if surname.is_some() {
                s.push_str("</ul></section>");
                surname = None;
            }
            let _ = write!(s, r#"<h2 class="letter" id="l-{0}">{0}</h2>"#, h(&l));
            letter = l;
        }
        let sn = p.surname().trim().to_string();
        if surname.as_deref() != Some(sn.as_str()) {
            if surname.is_some() {
                s.push_str("</ul></section>");
            }
            let _ = write!(
                s,
                r#"<section class="surname" id="{}"><h3>{}</h3><ul>"#,
                h(&surname_anchor(&sn)),
                if sn.is_empty() {
                    "(bez příjmení)".to_string()
                } else {
                    h(&sn)
                }
            );
            surname = Some(sn);
        }
        let _ = write!(s, "<li>{}</li>", person_link(&p.card.person));
    }
    if surname.is_some() {
        s.push_str("</ul></section>");
    }
    s.push_str("</div>");
    c.page("osoby.html", "osoby.html", "Osoby", "list", &s)
}

fn search_page(c: &Ctx) -> SiteFile {
    c.page(
        "hledani.html",
        "",
        "Hledání",
        "search-page",
        r#"<h1>Hledání</h1><form class="big-search" action="hledani.html"><input type="search" name="q" aria-label="Hledat osobu" placeholder="Jméno, příjmení nebo rok…"><button>Hledat</button></form><ul id="vysledky" class="results-list"></ul><noscript><p>Hledání potřebuje JavaScript. Použijte <a href="osoby.html">seznam osob</a>.</p></noscript>"#,
    )
}

// ── hierarchický seznam ──

fn hierarchy_page(c: &Ctx) -> SiteFile {
    let m = c.m;
    let mut roots: Vec<PersonId> = Vec::new();
    match c.o.main_person.filter(|id| m.index.contains_key(id)) {
        Some(id) => roots.push(id),
        None => {
            // zakladatelé rodů: osoby bez rodičů na webu, které mají potomky
            let mut scored: Vec<(usize, &Person)> = m
                .people
                .iter()
                .filter(|p| p.card.parents.is_empty())
                .filter(|p| {
                    // u páru stačí jeden zakladatel (muž, nebo kdo je první)
                    !p.card.unions.iter().any(|u| {
                        u.partner.as_ref().is_some_and(|q| {
                            m.person(q.id).is_some_and(|q| {
                                q.card.parents.is_empty()
                                    && (q.summary.sex == Sex::Male && p.summary.sex != Sex::Male
                                        || (q.summary.sex == p.summary.sex && q.id() < p.id()))
                            })
                        })
                    })
                })
                .map(|p| (descendants(m, p.id()), p))
                .filter(|(n, _)| *n > 0)
                .collect();
            scored.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.id().cmp(&b.1.id())));
            roots = scored.into_iter().map(|(_, p)| p.id()).collect();
        }
    }
    let mut s = String::from(
        r#"<h1>Rody</h1><p class="note">Potomci po generacích. Větve lze sbalit a rozbalit kliknutím na šipku.</p><div class="toolbar"><button data-details="open">Rozbalit vše</button><button data-details="close">Sbalit vše</button></div><div class="hierarchy">"#,
    );
    let mut seen = HashSet::new();
    for id in roots {
        hierarchy_node(c, id, 1, &mut seen, &mut s);
    }
    s.push_str("</div>");
    c.page("rody.html", "rody.html", "Rody", "hierarchy-page", &s)
}

fn descendants(m: &Model, id: PersonId) -> usize {
    let mut seen = HashSet::new();
    let mut stack = vec![id];
    while let Some(i) = stack.pop() {
        if let Some(p) = m.person(i) {
            for u in &p.card.unions {
                for ch in &u.children {
                    if seen.insert(ch.id) {
                        stack.push(ch.id);
                    }
                }
            }
        }
    }
    seen.len()
}

fn hierarchy_node(
    c: &Ctx,
    id: PersonId,
    generation: usize,
    seen: &mut HashSet<PersonId>,
    s: &mut String,
) {
    let Some(p) = c.m.person(id) else { return };
    if !seen.insert(id) {
        let _ = write!(
            s,
            r#"<div class="node repeat"><span class="gen">{generation}.</span> {} <span class="years">(viz výše)</span></div>"#,
            person_link(&p.card.person)
        );
        return;
    }
    let has_children = p.card.unions.iter().any(|u| !u.children.is_empty());
    let partners: Vec<String> = p
        .card
        .unions
        .iter()
        .filter_map(|u| u.partner.as_ref())
        .map(|q| format!(r#"<span class="partner">⚭ {}</span>"#, person_link(q)))
        .collect();
    let head = format!(
        r#"<span class="gen">{generation}.</span> {} {}"#,
        person_link(&p.card.person),
        partners.join(" ")
    );
    if !has_children {
        let _ = write!(s, r#"<div class="node">{head}</div>"#);
        return;
    }
    let _ = write!(
        s,
        r#"<details class="node"{}><summary>{head}</summary><div class="children">"#,
        if generation < 4 { " open" } else { "" }
    );
    for u in &p.card.unions {
        for ch in &u.children {
            hierarchy_node(c, ch.id, generation + 1, seen, s);
        }
    }
    s.push_str("</div></details>");
}

// ── tabulka ──

fn first_event<'a>(p: &'a Person, kind: &str) -> Option<&'a CardEvent> {
    p.card
        .events
        .iter()
        .filter(|e| e.kind == kind)
        .max_by_key(|e| e.primary)
}

fn sort_key(text: &str) -> String {
    point(text)
        .map(|d| d.sort_key().to_string())
        .unwrap_or_default()
}

fn table(c: &Ctx) -> SiteFile {
    let mut s = String::from(
        r##"<h1>Tabulka osob</h1><input class="filter" type="search" placeholder="Filtrovat tabulku…" aria-label="Filtrovat tabulku" data-filter="#tabulka tbody tr"><p class="note">Kliknutím na záhlaví sloupce se tabulka seřadí.</p><div class="table-wrap"><table id="tabulka" class="sortable"><thead><tr><th>Příjmení</th><th>Jméno</th><th>Narození</th><th>Místo narození</th><th>Úmrtí</th><th>Místo úmrtí</th><th data-type="num">Věk</th></tr></thead><tbody>"##,
    );
    for p in &c.m.people {
        let b = first_event(p, "birth");
        let d = first_event(p, "death");
        let bd = b.map(|e| e.date.as_str()).unwrap_or("");
        let dd = d.map(|e| e.date.as_str()).unwrap_or("");
        let a = match (point(bd), point(dd)) {
            (Some(x), Some(y)) => age(x, y).map(|a| a.to_string()),
            (Some(x), None) if p.living => age(x, c.m.today).map(|a| a.to_string()),
            _ => None,
        }
        .unwrap_or_default();
        let _ = write!(
            s,
            r#"<tr><td>{}</td><td><a href="{}">{}</a></td><td data-sort="{}">{}</td><td>{}</td><td data-sort="{}">{}</td><td>{}</td><td>{a}</td></tr>"#,
            h(p.surname()),
            person_url(p.id()),
            h(if p.summary.given.trim().is_empty() {
                "(bez jména)"
            } else {
                &p.summary.given
            }),
            sort_key(bd),
            h(bd),
            h(b.map(|e| e.place.as_str()).unwrap_or("")),
            sort_key(dd),
            h(dd),
            h(d.map(|e| e.place.as_str()).unwrap_or("")),
        );
    }
    s.push_str("</tbody></table></div>");
    c.page("tabulka.html", "tabulka.html", "Tabulka", "table-page", &s)
}

// ── strom ──

fn tree_page(c: &Ctx) -> SiteFile {
    c.page(
        "strom.html",
        "strom.html",
        "Strom",
        "tree-page",
        r##"<div class="tree-bar"><h1 id="strom-nadpis">Strom</h1>
<label>Předci <select id="strom-nahoru"><option>0</option><option>1</option><option>2</option><option selected>3</option><option>4</option><option>5</option><option>6</option></select></label>
<label>Potomci <select id="strom-dolu"><option>0</option><option>1</option><option selected>2</option><option>3</option><option>4</option><option>5</option></select></label>
<span class="zoom"><button id="strom-mensi" aria-label="Zmenšit">−</button><button id="strom-cely">Celý strom</button><button id="strom-vetsi" aria-label="Zvětšit">+</button></span>
<a id="strom-karta" class="button" href="#">Karta osoby</a></div>
<div id="strom" class="tree" tabindex="0" aria-label="Interaktivní strom: táhnutím posunete, kolečkem myši přiblížíte, kliknutím na osobu ji dáte doprostřed"></div>
<p class="note">Kliknutím na osobu ji dáte doprostřed stromu, dvojklikem otevřete její kartu. Strom lze posouvat tažením a přibližovat kolečkem myši nebo prsty.</p>
<noscript><p>Interaktivní strom potřebuje JavaScript.</p></noscript>"##,
    )
}

// ── místa ──

fn places(c: &Ctx) -> SiteFile {
    let mut map: BTreeMap<String, Vec<(String, String)>> = BTreeMap::new();
    let mut add = |place: &str, link: String, role: String| {
        let place = place.trim();
        if !place.is_empty() {
            map.entry(place.to_string()).or_default().push((link, role));
        }
    };
    for p in &c.m.people {
        for e in &p.card.events {
            add(
                &e.place,
                person_link(&p.card.person),
                event_label(&e.kind).to_lowercase(),
            );
        }
    }
    for f in c.m.families.values() {
        let names: Vec<String> = f
            .partners
            .iter()
            .filter_map(|id| c.m.person(*id))
            .map(|p| person_link(&p.card.person))
            .collect();
        for e in &f.events {
            add(
                &e.place,
                format!(
                    r#"{} <a class="union" href="{}">(svazek)</a>"#,
                    names.join(" a "),
                    family_url(f.id)
                ),
                event_label(&e.kind).to_lowercase(),
            );
        }
    }
    let mut names: Vec<&String> = map.keys().collect();
    names.sort_by(|a, b| cmp_cs(a, b));
    let mut s = String::from(
        r##"<h1>Místa</h1><input class="filter" type="search" placeholder="Filtrovat místa…" aria-label="Filtrovat místa" data-filter="#mista section">"##,
    );
    if names.is_empty() {
        s.push_str(r#"<p class="note">V rodokmenu nejsou zveřejněná žádná místa.</p>"#);
    }
    s.push_str(r#"<div id="mista" class="columns">"#);
    for name in names {
        let _ = write!(
            s,
            r#"<section class="place"><h2>{}{}</h2><ul>"#,
            h(name),
            map_link(name, c.o.maps)
        );
        let mut items = map[name].clone();
        items.dedup();
        for (link, role) in items {
            let _ = write!(
                s,
                r#"<li>{link} <span class="role">{}</span></li>"#,
                h(&role)
            );
        }
        s.push_str("</ul></section>");
    }
    s.push_str("</div>");
    c.page("mista.html", "mista.html", "Místa", "places-page", &s)
}

// ── fotky, dokumenty, soubory ──

fn media_thumb(c: &Ctx, item: &super::model::Media) -> String {
    let id = item.info.id;
    let title = if item.info.title.trim().is_empty() {
        format!("{} {id}", kind_label(&item.info.kind))
    } else {
        item.info.title.clone()
    };
    let visual = if is_image(c.m, id) {
        format!(
            r#"<img src="{}" alt="" loading="lazy">"#,
            media_file(c.m, id)
        )
    } else {
        format!(
            r#"<span class="file-icon">{}</span>"#,
            h(&c.m
                .exts
                .get(&id)
                .cloned()
                .unwrap_or_default()
                .to_uppercase())
        )
    };
    format!(
        r#"<a class="thumb" href="{}">{visual}<span class="caption">{}{}</span></a>"#,
        media_page_url(id),
        h(&title),
        if item.info.year.trim().is_empty() {
            String::new()
        } else {
            format!(
                r#" <span class="years">{}</span>"#,
                h(item.info.year.trim())
            )
        }
    )
}

fn kind_label(kind: &str) -> &'static str {
    match kind {
        "photo" => "Fotografie",
        "document" => "Dokument",
        _ => "Soubor",
    }
}

fn gallery(c: &Ctx, kind: &str, href: &str, title: &str) -> SiteFile {
    let mut s = format!(r#"<h1>{}</h1><div class="gallery">"#, h(title));
    for item in c.media_of(kind) {
        s.push_str(&media_thumb(c, item));
    }
    s.push_str("</div>");
    c.page(href, href, title, "gallery-page", &s)
}

fn media_page(c: &Ctx, item: &super::model::Media) -> SiteFile {
    let id = item.info.id;
    let title = if item.info.title.trim().is_empty() {
        format!("{} {id}", kind_label(&item.info.kind))
    } else {
        item.info.title.clone()
    };
    let file = media_file(c.m, id);
    let mut s = format!(r#"<h1>{}</h1>"#, h(&title));
    if is_image(c.m, id) {
        let _ = write!(
            s,
            r#"<figure class="media-view"><a href="{file}"><img src="{file}" alt="{}"></a></figure>"#,
            h(&title)
        );
    }
    s.push_str(r#"<dl class="facts">"#);
    let _ = write!(s, "<dt>Druh</dt><dd>{}</dd>", kind_label(&item.info.kind));
    if !item.info.year.trim().is_empty() {
        let _ = write!(s, "<dt>Rok</dt><dd>{}</dd>", h(item.info.year.trim()));
    }
    let people: Vec<String> = item
        .people
        .iter()
        .filter_map(|id| c.m.person(*id))
        .map(|p| person_link(&p.card.person))
        .collect();
    if !people.is_empty() {
        let _ = write!(s, "<dt>Osoby</dt><dd>{}</dd>", people.join(", "));
    }
    s.push_str("</dl>");
    if !item.info.comment.trim().is_empty() {
        s.push_str(&paragraphs(&item.info.comment));
    }
    let _ = write!(
        s,
        r#"<p><a class="button" href="{file}" download>Stáhnout soubor</a></p>"#
    );
    let back = match item.info.kind.as_str() {
        "photo" => "fotografie.html",
        "document" => "dokumenty.html",
        _ => "soubory.html",
    };
    c.page(&media_page_url(id), back, &title, "media-page", &s)
}

// ── osoba ──

fn event_row(e: &CardEvent, c: &Ctx) -> String {
    let mut s = format!(
        r#"<tr><th scope="row">{}</th><td>"#,
        h(&event_label(&e.kind))
    );
    let mut parts = Vec::new();
    if !e.description.trim().is_empty() {
        parts.push(format!("<strong>{}</strong>", h(e.description.trim())));
    }
    if !e.date.trim().is_empty() {
        parts.push(format!(r#"<span class="date">{}</span>"#, h(e.date.trim())));
    }
    if !e.place.trim().is_empty() {
        parts.push(format!(
            r#"<span class="place">{}{}</span>"#,
            h(e.place.trim()),
            map_link(e.place.trim(), c.o.maps)
        ));
    }
    s.push_str(&parts.join(", "));
    for d in &e.details {
        if !d.value.trim().is_empty() {
            let _ = write!(
                s,
                r#"<div class="detail">{}: {}</div>"#,
                h(&detail_label(&d.kind)),
                h(d.value.trim())
            );
        }
    }
    s.push_str("</td></tr>");
    s
}

fn refs_list(title: &str, refs: &[PersonRef]) -> String {
    if refs.is_empty() {
        return String::new();
    }
    let mut s = format!(r#"<h3>{}</h3><ul class="people">"#, h(title));
    for r in refs {
        let _ = write!(s, "<li>{}</li>", person_link(r));
    }
    s.push_str("</ul>");
    s
}

/// Vývod předků na tři generace (rodiče, prarodiče, praprarodiče).
fn pedigree(c: &Ctx, p: &Person) -> String {
    fn parents_of(m: &Model, id: PersonId) -> (Option<PersonRef>, Option<PersonRef>) {
        m.person(id)
            .and_then(|p| p.card.parents.first())
            .map(|f| (f.father.clone(), f.mother.clone()))
            .unwrap_or((None, None))
    }
    let mut gens: Vec<Vec<Option<PersonRef>>> = vec![vec![Some(p.card.person.clone())]];
    for _ in 0..3 {
        let prev = gens.last().cloned().unwrap_or_default();
        let next: Vec<Option<PersonRef>> = prev
            .iter()
            .flat_map(|r| match r {
                Some(r) => {
                    let (f, m) = parents_of(c.m, r.id);
                    [f, m]
                }
                None => [None, None],
            })
            .collect();
        if next.iter().all(Option::is_none) {
            break;
        }
        gens.push(next);
    }
    if gens.len() < 2 {
        return String::new();
    }
    let rows = 1 << (gens.len() - 1);
    let mut s = format!(
        r#"<section class="card pedigree-card"><h2>Předci</h2><div class="pedigree" style="--cols:{};--rows:{rows}">"#,
        gens.len()
    );
    for (g, people) in gens.iter().enumerate() {
        let span = rows / people.len();
        for (i, r) in people.iter().enumerate() {
            let pos = format!(
                "grid-column:{};grid-row:{} / span {span}",
                g + 1,
                i * span + 1
            );
            match r {
                Some(r) => {
                    let _ = write!(
                        s,
                        r#"<div class="slot {}" style="{pos}">{}</div>"#,
                        sex_class(r.sex),
                        person_link(r)
                    );
                }
                None => {
                    let _ = write!(s, r#"<div class="slot empty" style="{pos}"></div>"#);
                }
            }
        }
    }
    s.push_str("</div></section>");
    s
}

fn person_page(c: &Ctx, p: &Person, i: usize) -> SiteFile {
    let card = &p.card;
    let r = &card.person;
    let mut s = String::from(r#"<article class="person-page">"#);

    // záhlaví
    let birth_name = card
        .names
        .iter()
        .find(|n| n.kind == NameKind::Birth)
        .map(|n| n.surname.trim())
        .filter(|sn| !sn.is_empty() && *sn != p.summary.surname.trim());
    let _ = write!(
        s,
        r#"<header class="person-head {}">{}<div><h1>{}</h1>"#,
        sex_class(r.sex),
        c.portrait(r, "portrait"),
        h(&full_name(p))
    );
    if let Some(bn) = birth_name {
        let _ = write!(
            s,
            r#"<p class="subtitle">{} {}</p>"#,
            by_sex(r.sex, "rozený", "rozená"),
            h(bn)
        );
    }
    let birth = first_event(p, "birth");
    let death = first_event(p, "death");
    let mut life = Vec::new();
    if let Some(b) = birth.map(date_place).filter(|t| !t.is_empty()) {
        life.push(format!("* {}", h(&b)));
    }
    if let Some(d) = death.map(date_place).filter(|t| !t.is_empty()) {
        life.push(format!("† {}", h(&d)));
    }
    let b = birth.and_then(|e| point(&e.date));
    let a = match (b, death.and_then(|e| point(&e.date))) {
        (Some(b), Some(d)) => age(b, d).map(|a| {
            format!(
                "{} {a} let",
                by_sex(r.sex, "zemřel ve věku", "zemřela ve věku")
            )
        }),
        (Some(b), None) if p.living => age(b, c.m.today).map(|a| format!("{a} let")),
        _ => None,
    };
    if let Some(a) = a {
        life.push(h(&a));
    }
    if !life.is_empty() {
        let _ = write!(s, r#"<p class="life">{}</p>"#, life.join(" · "));
    }
    if c.nav.iter().any(|n| n.href == "strom.html") {
        let _ = write!(
            s,
            r#"<p><a class="button" href="strom.html#{}">Zobrazit ve stromu</a></p>"#,
            p.id()
        );
    }
    s.push_str("</div></header><div class=\"person-grid\"><div class=\"col\">");

    // události
    if !card.events.is_empty() {
        s.push_str(r#"<section class="card"><h2>Životní události</h2><table class="events">"#);
        for e in &card.events {
            s.push_str(&event_row(e, c));
        }
        s.push_str("</table></section>");
    }

    // další jména a údaje
    let other_names: Vec<String> = card
        .names
        .iter()
        .filter(|n| n.kind != NameKind::Primary)
        .map(|n| {
            let kind = match n.kind {
                NameKind::Birth => "rodné jméno",
                NameKind::Married => "jméno po sňatku",
                NameKind::Nickname => "přezdívka",
                NameKind::Primary => "",
            };
            format!(
                "{} <span class=\"years\">({kind})</span>",
                h(format!("{} {}", n.given, n.surname).trim())
            )
        })
        .collect();
    if !card.attributes.is_empty() || !other_names.is_empty() {
        s.push_str(r#"<section class="card"><h2>Údaje</h2><dl class="facts">"#);
        if !other_names.is_empty() {
            let _ = write!(
                s,
                "<dt>Další jména</dt><dd>{}</dd>",
                other_names.join("<br>")
            );
        }
        for a in &card.attributes {
            let v = a.value.trim();
            let value = match a.kind.as_str() {
                "email" => format!(r#"<a href="mailto:{0}">{0}</a>"#, h(v)),
                "phone" => format!(r#"<a href="tel:{}">{}</a>"#, h(&v.replace(' ', "")), h(v)),
                "web" => {
                    let url = if v.contains("://") {
                        v.to_string()
                    } else {
                        format!("https://{v}")
                    };
                    format!(r#"<a href="{}" rel="noopener">{}</a>"#, h(&url), h(v))
                }
                _ => h(v),
            };
            let _ = write!(
                s,
                "<dt>{}</dt><dd>{value}</dd>",
                h(&attribute_label(&a.kind, a.label.as_deref()))
            );
        }
        s.push_str("</dl></section>");
    }

    // poznámky a matriky
    for (kind, title) in [("note", "Poznámky"), ("registry", "Matriky")] {
        let notes: String = card
            .notes
            .iter()
            .filter(|n| n.kind == kind)
            .map(|n| paragraphs(&n.text))
            .collect();
        if !notes.is_empty() {
            let _ = write!(
                s,
                r#"<section class="card"><h2>{title}</h2>{notes}</section>"#
            );
        }
    }

    // média
    for (kind, title) in [
        ("photo", "Fotografie"),
        ("document", "Dokumenty"),
        ("file", "Soubory a doklady"),
    ] {
        let items: Vec<String> = card
            .media
            .iter()
            .filter(|x| {
                x.kind == kind
                    || (kind == "file" && !matches!(x.kind.as_str(), "photo" | "document"))
            })
            .filter_map(|x| c.m.media.get(&x.id))
            .map(|x| media_thumb(c, x))
            .collect();
        if !items.is_empty() {
            let _ = write!(
                s,
                r#"<section class="card"><h2>{title}</h2><div class="gallery small">{}</div></section>"#,
                items.concat()
            );
        }
    }
    s.push_str(r#"</div><div class="col">"#);

    // rodina
    let mut family = String::new();
    for f in &card.parents {
        let _ = write!(
            family,
            "<h3>{}</h3><ul class=\"people\">",
            capitalize_first(relation_label(&f.relation))
        );
        for (role, r) in [("otec", &f.father), ("matka", &f.mother)] {
            if let Some(r) = r {
                let _ = write!(
                    family,
                    r#"<li><span class="role">{role}</span> {}</li>"#,
                    person_link(r)
                );
            }
        }
        family.push_str("</ul>");
        family.push_str(&refs_list("Sourozenci", &f.siblings));
        family.push_str(&refs_list(
            "Nevlastní sourozenci po otci",
            &f.paternal_half_siblings,
        ));
        family.push_str(&refs_list(
            "Nevlastní sourozenci po matce",
            &f.maternal_half_siblings,
        ));
    }
    for u in &card.unions {
        let marriage = u
            .events
            .iter()
            .find(|e| e.kind == "marriage")
            .map(date_place)
            .filter(|t| !t.is_empty());
        let _ = write!(
            family,
            r#"<div class="union"><h3><a href="{}">{}</a></h3>"#,
            family_url(u.family_id),
            union_label(&u.kind)
        );
        if let Some(q) = &u.partner {
            let _ = write!(
                family,
                r#"<p><span class="role">{}</span> {}</p>"#,
                partner_role(&u.kind, q.sex),
                person_link(q)
            );
        }
        if let Some(mg) = marriage {
            let _ = write!(family, r#"<p class="date">⚭ {}</p>"#, h(&mg));
        }
        if !u.children.is_empty() {
            family.push_str(r#"<ul class="people children">"#);
            for ch in &u.children {
                let _ = write!(
                    family,
                    r#"<li><span class="role">{}</span> {}</li>"#,
                    by_sex(ch.sex, "syn", "dcera"),
                    person_link(ch)
                );
            }
            family.push_str("</ul>");
        }
        family.push_str("</div>");
    }
    if !family.is_empty() {
        let _ = write!(
            s,
            r#"<section class="card family"><h2>Rodina</h2>{family}</section>"#
        );
    }
    if c.o.person_tree {
        s.push_str(&pedigree(c, p));
    }
    s.push_str("</div></div>");

    // předchozí a další osoba v abecedním seznamu
    let prev = i.checked_sub(1).and_then(|j| c.m.people.get(j));
    let next = c.m.people.get(i + 1);
    s.push_str(r#"<nav class="pager">"#);
    if let Some(q) = prev {
        let _ = write!(
            s,
            r#"<a rel="prev" href="{}">← {}</a>"#,
            person_url(q.id()),
            h(&q.card.person.name)
        );
    }
    s.push_str(r#"<a href="osoby.html">Seznam osob</a>"#);
    if let Some(q) = next {
        let _ = write!(
            s,
            r#"<a rel="next" href="{}">{} →</a>"#,
            person_url(q.id()),
            h(&q.card.person.name)
        );
    }
    s.push_str("</nav></article>");
    c.page(
        &person_url(p.id()),
        "osoby.html",
        &full_name(p),
        "person",
        &s,
    )
}

fn capitalize_first(s: &str) -> String {
    let mut ch = s.chars();
    match ch.next() {
        Some(f) => f.to_uppercase().chain(ch).collect(),
        None => String::new(),
    }
}

fn partner_role(kind: &str, sex: Sex) -> &'static str {
    match (kind, sex) {
        ("married", Sex::Female) => "manželka",
        ("married", _) => "manžel",
        ("divorced", Sex::Female) => "bývalá manželka",
        ("divorced", _) => "bývalý manžel",
        (_, Sex::Female) => "partnerka",
        _ => "partner",
    }
}

// ── svazek ──

fn family_page(c: &Ctx, f: &super::model::Family) -> SiteFile {
    let partners: Vec<&Person> = f.partners.iter().filter_map(|id| c.m.person(*id)).collect();
    let title = partners
        .iter()
        .map(|p| p.card.person.name.clone())
        .collect::<Vec<_>>()
        .join(" a ");
    let mut s = format!(
        r#"<article class="family-page"><p class="kicker">{}</p><h1>{}</h1><div class="couple">"#,
        union_label(&f.kind),
        h(&title)
    );
    for p in &partners {
        let _ = write!(
            s,
            r#"<div class="card partner-card">{}<div>{}</div></div>"#,
            c.portrait(&p.card.person, "portrait small"),
            person_link(&p.card.person)
        );
    }
    s.push_str("</div>");
    if !f.events.is_empty() {
        s.push_str(r#"<section class="card"><h2>Události</h2><table class="events">"#);
        for e in &f.events {
            s.push_str(&event_row(e, c));
        }
        s.push_str("</table></section>");
    }
    let children: Vec<PersonRef> = f
        .children
        .iter()
        .filter_map(|id| c.m.person(*id))
        .map(|p| p.card.person.clone())
        .collect();
    if !children.is_empty() {
        s.push_str(r#"<section class="card"><h2>Děti</h2><ul class="people">"#);
        for ch in &children {
            let _ = write!(
                s,
                r#"<li><span class="role">{}</span> {}</li>"#,
                by_sex(ch.sex, "syn", "dcera"),
                person_link(ch)
            );
        }
        s.push_str("</ul></section>");
    }
    s.push_str("</article>");
    c.page(&family_url(f.id), "osoby.html", &title, "family", &s)
}

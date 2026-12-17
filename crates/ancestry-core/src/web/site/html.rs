//! Pomůcky pro psaní HTML: escapování, popisky, odkazy na osoby a rámec stránky.

use std::fmt::Write;

use crate::card::{CardEvent, PersonRef};
use crate::model::{PersonId, Sex};

use super::model::{Person, point};
use super::{MapProvider, SiteOptions};

/// Escapování textu pro HTML (text i hodnoty atributů).
pub(crate) fn h(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            c => out.push(c),
        }
    }
    out
}

/// Víceřádkový text jako odstavce.
pub(crate) fn paragraphs(s: &str) -> String {
    s.split("\n\n")
        .map(str::trim)
        .filter(|p| !p.is_empty())
        .map(|p| format!("<p>{}</p>", h(p).replace('\n', "<br>")))
        .collect()
}

/// Kódování části adresy URL (pro odkazy do map).
pub(crate) fn url_encode(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char)
            }
            b' ' => out.push('+'),
            _ => {
                let _ = write!(out, "%{b:02X}");
            }
        }
    }
    out
}

pub(crate) fn person_url(id: PersonId) -> String {
    format!("osoba-{id}.html")
}

pub(crate) fn family_url(id: i64) -> String {
    format!("svazek-{id}.html")
}

pub(crate) fn media_page_url(id: i64) -> String {
    format!("medium-{id}.html")
}

pub(crate) fn event_label(kind: &str) -> String {
    match kind {
        "birth" => "Narození",
        "baptism" => "Křest",
        "death" => "Úmrtí",
        "burial" => "Pohřeb",
        "marriage" => "Sňatek",
        "divorce" => "Rozvod",
        "residence" => "Bydliště",
        "occupation" => "Povolání",
        "education" => "Vzdělání",
        other => return capitalize(other),
    }
    .into()
}

pub(crate) fn detail_label(kind: &str) -> String {
    match kind {
        "cause" => "příčina",
        "officiant" => "oddávající",
        "witnesses" => "svědci",
        "godparent" => "kmotr",
        other => return other.to_string(),
    }
    .into()
}

pub(crate) fn attribute_label(kind: &str, label: Option<&str>) -> String {
    if let Some(l) = label.filter(|l| !l.trim().is_empty()) {
        return l.to_string();
    }
    if let Some(n) = kind.strip_prefix("custom") {
        return format!("Vlastní údaj {n}");
    }
    match kind {
        "email" => "E-mail",
        "phone" => "Telefon",
        "web" => "Web",
        "religion" => "Vyznání",
        "nationality" => "Národnost",
        "citizenship" => "Státní občanství",
        other => return capitalize(other),
    }
    .into()
}

pub(crate) fn union_label(kind: &str) -> &'static str {
    match kind {
        "married" => "Manželství",
        "divorced" => "Rozvedené manželství",
        _ => "Partnerský svazek",
    }
}

pub(crate) fn relation_label(kind: &str) -> &'static str {
    match kind {
        "adopted" => "adoptivní rodiče",
        "step" => "nevlastní rodiče",
        "foster" => "pěstouni",
        _ => "rodiče",
    }
}

fn capitalize(s: &str) -> String {
    let mut c = s.chars();
    match c.next() {
        Some(f) => f.to_uppercase().chain(c).collect(),
        None => String::new(),
    }
}

/// Rodová podoba slova.
pub(crate) fn by_sex<'a>(sex: Sex, male: &'a str, female: &'a str) -> &'a str {
    if sex == Sex::Female { female } else { male }
}

pub(crate) fn sex_class(sex: Sex) -> &'static str {
    match sex {
        Sex::Male => "m",
        Sex::Female => "f",
        Sex::Unknown => "u",
    }
}

/// Roky života pro seznamy: „1900–1970“, „* 1900“, „† 1970“.
pub(crate) fn years(birth: Option<&str>, death: Option<&str>) -> String {
    let y = |t: Option<&str>| t.and_then(point).map(|d| d.year.to_string());
    match (y(birth), y(death)) {
        (Some(b), Some(d)) => format!("{b}–{d}"),
        (Some(b), None) => format!("* {b}"),
        (None, Some(d)) => format!("† {d}"),
        (None, None) if death.is_some() => "†".into(),
        _ => String::new(),
    }
}

pub(crate) fn ref_years(r: &PersonRef) -> String {
    years(r.birth.as_deref(), r.death.as_deref())
}

/// Odkaz na osobu se jménem a roky.
pub(crate) fn person_link(r: &PersonRef) -> String {
    let y = ref_years(r);
    let name = if r.name.trim().is_empty() {
        "(bez jména)"
    } else {
        &r.name
    };
    format!(
        r#"<a class="person {}" href="{}">{}</a>{}"#,
        sex_class(r.sex),
        person_url(r.id),
        h(name),
        if y.is_empty() {
            String::new()
        } else {
            format!(r#" <span class="years">{}</span>"#, h(&y))
        }
    )
}

/// Odkaz na hledání místa v mapě.
pub(crate) fn map_link(place: &str, provider: MapProvider) -> String {
    let q = url_encode(place);
    let url = match provider {
        MapProvider::None => return String::new(),
        MapProvider::MapyCz => format!("https://mapy.com/fnc/v1/search?query={q}"),
        MapProvider::Google => format!("https://www.google.com/maps/search/?api=1&query={q}"),
        MapProvider::OpenStreetMap => format!("https://www.openstreetmap.org/search?query={q}"),
    };
    format!(
        r#" <a class="map" href="{}" target="_blank" rel="noopener" title="Zobrazit na mapě">mapa</a>"#,
        h(&url)
    )
}

/// Datum a místo události v jednom textu („3. 4. 1900, Tábor“).
pub(crate) fn date_place(e: &CardEvent) -> String {
    [e.date.trim(), e.place.trim()]
        .into_iter()
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join(", ")
}

/// Celé jméno s tituly.
pub(crate) fn full_name(p: &Person) -> String {
    let name = p
        .card
        .names
        .iter()
        .find(|n| n.kind == crate::model::NameKind::Primary)
        .or(p.card.names.first());
    let base = if p.card.person.name.trim().is_empty() {
        "(bez jména)".to_string()
    } else {
        p.card.person.name.clone()
    };
    match name {
        Some(n) => {
            let mut s = String::new();
            if !n.prefix_title.trim().is_empty() {
                s.push_str(n.prefix_title.trim());
                s.push(' ');
            }
            s.push_str(&base);
            if !n.suffix_title.trim().is_empty() {
                s.push_str(", ");
                s.push_str(n.suffix_title.trim());
            }
            s
        }
        None => base,
    }
}

/// Položka hlavní nabídky.
pub(crate) struct NavItem {
    pub href: &'static str,
    pub label: &'static str,
}

/// Rámec stránky: hlavička s nabídkou a hledáním, obsah, patička.
pub(crate) fn page(
    options: &SiteOptions,
    nav: &[NavItem],
    current: &str,
    title: &str,
    body_class: &str,
    content: &str,
) -> String {
    let site = h(&options.title);
    let full_title = if title.is_empty() || title == options.title {
        site.clone()
    } else {
        format!("{} – {site}", h(title))
    };
    let mut menu = String::new();
    for item in nav {
        let _ = write!(
            menu,
            r#"<a href="{}"{}>{}</a>"#,
            item.href,
            if item.href == current {
                r#" aria-current="page""#
            } else {
                ""
            },
            item.label
        );
    }
    let footer_author = if options.author.trim().is_empty() {
        String::new()
    } else {
        format!("{} · ", h(options.author.trim()))
    };
    format!(
        r##"<!DOCTYPE html>
<html lang="cs" data-theme="{theme}">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<meta name="generator" content="Ancestry 2">
<title>{full_title}</title>
<link rel="stylesheet" href="assets/style.css">
<script src="assets/data.js" defer></script>
<script src="assets/app.js" defer></script>
</head>
<body class="{body_class}">
<a class="skip" href="#obsah">Přeskočit na obsah</a>
<header class="top">
  <a class="brand" href="index.html">{site}</a>
  <button class="menu-toggle" aria-label="Nabídka" aria-expanded="false">☰</button>
  <nav class="menu">{menu}</nav>
  <form class="search" role="search" action="hledani.html">
    <input type="search" name="q" placeholder="Hledat osobu…" aria-label="Hledat osobu" autocomplete="off">
    <div class="results" hidden></div>
  </form>
</header>
<main id="obsah">
{content}
</main>
<footer class="bottom">
  <span>{footer_author}Stav k {date}</span>
  <span>Vytvořeno programem <a href="https://ancestry.nethar.cz/">Ancestry 2</a></span>
  <button class="print" onclick="window.print()">Vytisknout</button>
</footer>
</body>
</html>
"##,
        theme = options.theme.code(),
        date = h(&options.date_text),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escaping_and_urls() {
        assert_eq!(
            h("<a href=\"x\">&'"),
            "&lt;a href=&quot;x&quot;&gt;&amp;&#39;"
        );
        assert_eq!(url_encode("Nové Město n. M."), "Nov%C3%A9+M%C4%9Bsto+n.+M.");
        assert_eq!(years(Some("3.4.1900"), Some("1970")), "1900–1970");
        assert_eq!(years(Some("asi 1900"), None), "* 1900");
        assert_eq!(years(None, Some("")), "†");
        assert_eq!(paragraphs("a\nb\n\nc<"), "<p>a<br>b</p><p>c&lt;</p>");
    }
}

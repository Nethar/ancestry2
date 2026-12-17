//! Čeština: zdroj textů jádra. Klíče jsou „oblast.název“; `#one/#few/#many/#other`
//! jsou tvary množného čísla, `@m/@f/@u` tvary podle pohlaví (muž, žena, neznámé).
//! U víceznačných textů je v komentáři, kde se zobrazují.

pub const TEXTS: &[(&str, &str)] = &[
    // ── úpravy rodokmenu: chyby ──
    ("edit.own_child", "Osoba nemůže být svým vlastním dítětem."),
    ("edit.own_parent", "Osoba nemůže být svým vlastním rodičem."),
    ("edit.both_parents", "Osoba už má oba rodiče."),
    ("edit.link_self", "Osobu nelze připojit k sobě samé."),
    ("edit.union_exists", "Tito partneři už spolu svazek mají."),
    ("edit.family_not_person", "Rodina nepatří k této osobě."),
    (
        "edit.has_parents_link_instead",
        "Tato osoba už rodiče má. Připojte ji raději jako rodiče k ní.",
    ),
    ("edit.has_parents", "Tato osoba už rodiče má."),
    ("edit.not_parent", "Zvolený rodič není rodičem této osoby."),
    ("edit.ident_taken", "Tento identifikátor už má jiná osoba."),
    ("edit.no_person", "Osoba neexistuje."),
    ("edit.no_family", "Rodina neexistuje."),
    // ── kroky historie (Zpět/Znovu, Historie změn); za krok se připojí jméno osoby ──
    ("history.add_person", "přidání osoby"),
    ("history.edit_person", "úprava osoby"),
    ("history.delete_person", "smazání osoby"),
    ("history.add_parent", "přidání rodiče"),
    ("history.add_partner", "přidání partnera"),
    ("history.add_child", "přidání dítěte"),
    ("history.add_sibling", "přidání sourozence"),
    // „přidání rodiče Jan Novák k osobě Petr Novák“
    ("history.to_person", "{step} k osobě {name}"),
    ("history.remove_child", "odebrání dítěte z rodiny"),
    ("history.remove_link", "odebrání vazby"),
    ("history.change_ident", "změna identifikátoru osoby"),
    ("history.reorder_partners", "změna pořadí partnerů"),
    ("history.edit_union", "úprava svazku"),
    ("history.rename_tree", "přejmenování rodokmenu"),
    // ── společné ──
    // osoba bez vyplněného jména
    ("common.no_name", "(bez jména)"),
    ("common.unknown_partner", "neznámý partner"),
    // ── názvy událostí a údajů (stejné jako v rozhraní) ──
    ("event.birth", "Narození"),
    ("event.baptism", "Křest"),
    ("event.death", "Úmrtí"),
    ("event.burial", "Pohřeb"),
    ("event.marriage", "Sňatek"),
    ("event.divorce", "Rozvod"),
    ("event.residence", "Bydliště"),
    ("event.occupation", "Povolání"),
    ("event.education", "Vzdělání"),
    // ── kontrola údajů (upozornění ve formuláři a kontrola rodokmenu) ──
    // příklady zápisu dat odpovídají tomu, čemu program rozumí v daném jazyce
    (
        "check.date_text",
        "Datum „{date}“ program nerozumí, uloží se jen jako text. Pište např. 12.3.1890, 3.1890, 1890, okolo 1890, před 1890, mezi 1880 a 1890.",
    ),
    ("check.no_such_day", "Den {day}.{month}.{year} neexistuje."),
    (
        "check.year_too_old",
        "Rok {year} je neobvykle dávno. Nechybí v datu číslice?",
    ),
    ("check.year_over_limit", "Rok {year} je za nastavenou mezí."),
    ("check.future", "Datum je v budoucnosti."),
    (
        "check.range_reversed",
        "V rozmezí je pozdější datum uvedeno jako první.",
    ),
    // začátek hlášky o rodiči: „Otec Jan Novák se narodil až po narození dítěte.“
    ("check.father", "Otec {name}"),
    ("check.mother", "Matka {name}"),
    ("check.parent", "Rodič {name}"),
    ("check.this_person", "Tato osoba"),
    ("check.new_parent", "Nový rodič"),
    ("check.with_child", "{message} (dítě {child})"),
    (
        "check.parent_born_after@m",
        "{who} se narodil až po narození dítěte.",
    ),
    (
        "check.parent_born_after@f",
        "{who} se narodila až po narození dítěte.",
    ),
    (
        "check.parent_born_after",
        "{who} se narodil(a) až po narození dítěte.",
    ),
    (
        "check.parent_too_young@m",
        "{who} by při narození dítěte měl méně než {age} let.",
    ),
    (
        "check.parent_too_young@f",
        "{who} by při narození dítěte měla méně než {age} let.",
    ),
    (
        "check.parent_too_young",
        "{who} by při narození dítěte měl(a) méně než {age} let.",
    ),
    (
        "check.parent_too_old@m",
        "{who} by při narození dítěte byl starší než {age} let.",
    ),
    (
        "check.parent_too_old@f",
        "{who} by při narození dítěte byla starší než {age} let.",
    ),
    (
        "check.parent_too_old",
        "{who} by při narození dítěte byl(a) starší než {age} let.",
    ),
    (
        "check.parent_died_before@m",
        "{who} zemřel před narozením dítěte.",
    ),
    (
        "check.parent_died_before@f",
        "{who} zemřela před narozením dítěte.",
    ),
    (
        "check.parent_died_before",
        "{who} zemřel(a) před narozením dítěte.",
    ),
    ("check.death_before_birth", "Úmrtí je dřív než narození."),
    ("check.too_old", "Osoba by se dožila víc než {age} let."),
    ("check.burial_before_death", "Pohřeb je dřív než úmrtí."),
    ("check.baptism_before_birth", "Křest je dřív než narození."),
    (
        "check.living_too_old",
        "Osoba je označena jako žijící, ale narodila se před více než {age} lety.",
    ),
    (
        "check.not_born_yet@m",
        "{name} se v té době ještě nenarodil.",
    ),
    (
        "check.not_born_yet@f",
        "{name} se v té době ještě nenarodila.",
    ),
    (
        "check.not_born_yet",
        "{name} se v té době ještě nenarodil(a).",
    ),
    ("check.younger_than@m", "{name} by měl méně než {age} let."),
    ("check.younger_than@f", "{name} by měla méně než {age} let."),
    ("check.younger_than", "{name} by měl(a) méně než {age} let."),
    ("check.already_dead@m", "{name} v té době už nežil."),
    ("check.already_dead@f", "{name} v té době už nežila."),
    ("check.already_dead", "{name} v té době už nežil(a)."),
    ("check.no_name", "Osoba nemá vyplněné jméno ani příjmení."),
    // „Sňatek s Janem Novákem“ – jméno je v 1. pádě: „Sňatek s Jan Novák“
    ("check.event_with", "{event} s {name}"),
    (
        "check.union_not_born",
        "osoba se v té době ještě nenarodila.",
    ),
    (
        "check.union_too_young",
        "osobě by bylo méně, než je nejnižší věk v nastavení.",
    ),
    ("check.union_dead", "osoba v té době už nežila."),
    (
        "check.duplicate",
        "Stejné jméno a datum narození má i jiná osoba ({others}). Není zapsaná dvakrát?",
    ),
    (
        "check.cycle",
        "Osoba je sama sobě předkem. Některý rodič je připojený chybně.",
    ),
    ("edit.union_not_person", "Svazek k této osobě nepatří."),
    // ── délka trvání (věk, délka manželství) ──
    ("time.years#one", "{n} rok"),
    ("time.years#few", "{n} roky"),
    ("time.years#many", "{n} let"),
    ("time.months#one", "{n} měsíc"),
    ("time.months#few", "{n} měsíce"),
    ("time.months#many", "{n} měsíců"),
    ("time.days#one", "{n} den"),
    ("time.days#few", "{n} dny"),
    ("time.days#many", "{n} dní"),
    // jen přibližně, když chybí den nebo měsíc
    ("time.about", "asi {time}"),
    // výčet: „72 let, 3 měsíce a 5 dní“
    ("common.list_and", "{list} a {last}"),
    // ── znamení zvěrokruhu ──
    ("zodiac.capricorn", "Kozoroh"),
    ("zodiac.aquarius", "Vodnář"),
    ("zodiac.pisces", "Ryby"),
    ("zodiac.aries", "Beran"),
    ("zodiac.taurus", "Býk"),
    ("zodiac.gemini", "Blíženci"),
    ("zodiac.cancer", "Rak"),
    ("zodiac.leo", "Lev"),
    ("zodiac.virgo", "Panna"),
    ("zodiac.libra", "Váhy"),
    ("zodiac.scorpio", "Štír"),
    ("zodiac.sagittarius", "Střelec"),
    // ── textové shrnutí osoby a svazku (Shrnutí, uložení do souboru, tisk) ──
    ("summary.married", "sňatek {date}"),
    (
        "summary.married_divorced",
        "sňatek {married}, rozvod {divorced}",
    ),
    ("summary.marriage_length", "délka manželství: {time}"),
    (
        "summary.marriage_length_still",
        "délka manželství: {time}, trvá dodnes",
    ),
    ("summary.birth_name", "rodné jméno: {name}"),
    ("summary.nickname", "přezdívka: {name}"),
    ("summary.born@m", "narozen: {what}"),
    ("summary.born@f", "narozena: {what}"),
    ("summary.born", "narozen(a): {what}"),
    ("summary.zodiac", "znamení: {sign}"),
    ("summary.baptized@m", "pokřtěn: {what}"),
    ("summary.baptized@f", "pokřtěna: {what}"),
    ("summary.baptized", "pokřtěn(a): {what}"),
    ("summary.died@m", "zemřel: {what}"),
    ("summary.died@f", "zemřela: {what}"),
    ("summary.died", "zemřel(a): {what}"),
    ("summary.buried@m", "pohřben: {what}"),
    ("summary.buried@f", "pohřbena: {what}"),
    ("summary.buried", "pohřben(a): {what}"),
    ("summary.age", "věk: {time}"),
    ("summary.lifespan", "délka života: {time}"),
    ("summary.father", "otec: {name}"),
    ("summary.mother", "matka: {name}"),
    // nadpis oddílu
    ("summary.siblings", "sourozenci"),
    // nadpis oddílu
    ("summary.half_siblings", "nevlastní sourozenci"),
    ("summary.paternal", "{name} (po otci)"),
    ("summary.maternal", "{name} (po matce)"),
    // nadpis oddílu
    ("summary.partners", "partneři"),
    // nadpis oddílu
    ("summary.children", "děti"),
    // nadpis oddílu
    ("summary.residence", "bydliště"),
    // nadpis oddílu
    ("summary.education", "vzdělání"),
    // nadpis oddílu
    ("summary.occupation", "povolání"),
    ("summary.attr.religion", "vyznání"),
    ("summary.attr.nationality", "národnost"),
    ("summary.attr.citizenship", "státní příslušnost"),
    ("summary.attr.email", "e-mail"),
    ("summary.attr.phone", "telefon"),
    ("summary.attr.web", "web"),
    ("summary.godparents", "kmotři: {names}"),
    // nadpis oddílu
    ("summary.registry", "Informace o matrikách"),
    // nadpis oddílu
    ("summary.notes", "Poznámky"),
    ("summary.couple", "{a} a {b}"),
    ("summary.kind_married", "manželé"),
    ("summary.kind_divorced", "rozvedení"),
    ("summary.kind_partners", "partneři (bez sňatku)"),
    ("summary.wedding", "sňatek: {what}"),
    ("summary.officiant", "oddávající: {names}"),
    ("summary.witnesses", "svědci: {names}"),
    ("summary.divorce", "rozvod: {what}"),
    ("summary.no_children", "společné děti: žádné"),
    ("summary.common_children", "společné děti ({n}):"),
];

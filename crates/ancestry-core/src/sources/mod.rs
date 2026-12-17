//! Prameny a citace: odkud údaje v rodokmenu pocházejí (matrika, sčítání lidu,
//! kniha …), a osoby zapsané u události v jiné roli (kmotr, svědek, oddávající).
//!
//! Pramen (`source`) se zapíše jednou za rodokmen, citace (`citation`) ho připojí
//! k události nebo k osobě s upřesněním (strana, folio, odkaz na sken).

/// Tabulky pramenů a citací (schéma verze 4). Lze spustit i nad souborem,
/// kde už jsou (migrace se tak nezastaví na rozpracovaném souboru).
pub(crate) const SOURCES_SCHEMA: &str = r#"
-- Pramen: matrika, sčítací arch, kniha, web …
CREATE TABLE IF NOT EXISTS source (
    id          INTEGER PRIMARY KEY,
    title       TEXT NOT NULL,
    author      TEXT NOT NULL DEFAULT '',
    -- archiv nebo jiné místo uložení (SOA Třeboň …)
    repository  TEXT NOT NULL DEFAULT '',
    -- signatura, inventární číslo
    call_number TEXT NOT NULL DEFAULT '',
    url         TEXT NOT NULL DEFAULT '',
    note        TEXT NOT NULL DEFAULT ''
);

-- Citace: pramen u události (event_id) nebo u osoby obecně (person_id).
CREATE TABLE IF NOT EXISTS citation (
    id        INTEGER PRIMARY KEY,
    source_id INTEGER NOT NULL REFERENCES source(id) ON DELETE CASCADE,
    event_id  INTEGER REFERENCES event(id) ON DELETE CASCADE,
    person_id INTEGER REFERENCES person(id) ON DELETE CASCADE,
    position  INTEGER NOT NULL DEFAULT 0,
    -- strana, folio, číslo zápisu
    page      TEXT NOT NULL DEFAULT '',
    -- odkaz přímo na snímek se zápisem
    url       TEXT NOT NULL DEFAULT '',
    note      TEXT NOT NULL DEFAULT ''
);
CREATE INDEX IF NOT EXISTS citation_source ON citation(source_id);
CREATE INDEX IF NOT EXISTS citation_event ON citation(event_id);
CREATE INDEX IF NOT EXISTS citation_person ON citation(person_id);
"#;

# Pokyny pro práci v repozitáři

- Ancestry 2 je kompletní remake programu Ancestry 1.0. Návrh a plán po etapách je
  v návrhovém dokumentu projektu; starý program je v repozitáři `nethar/ancestry`
  (adresář `Ancestry`), slouží jen jako zdroj funkcí a formátu souborů.
- Repozitář je veřejný. Nikdy necommitovat testovací rodokmeny (`.rod`, `.rodz`,
  `.rodx`, `.ged`, `.ancestry`) ani jiná osobní data. Testy používají jen
  syntetická data vytvořená v kódu.
- Texty pro uživatele a komentáře česky, identifikátory v kódu anglicky.
- Jádro (`crates/ancestry-core`) nesmí záviset na Tauri ani UI.
- Před commitem: `cargo fmt --all`, `cargo clippy --workspace --all-targets -- -D warnings`,
  `cargo test --workspace`, v `app/`: `npm run check`.

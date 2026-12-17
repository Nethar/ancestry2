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

## Paralelní vývoj

Na programu pracuje souběžně víc větví. Aby se nepotkávaly, platí:

- **Jedna funkce = vlastní soubory.** Každý blok má svůj adresář a sdílené soubory
  mění jen minimálně:
  - jádro: `crates/ancestry-core/src/<blok>/` (moduly `gedcom`, `web`, `calendar`,
    `search`, `media` jsou už zapsané v `lib.rs`; další podmoduly patří do adresáře bloku),
  - příkazy Tauri: `app/src-tauri/src/features/<blok>.rs`; příkazy se zapisují do
    `generate_handler!` v `lib.rs` **jen do vyhrazeného místa svého bloku**,
  - rozhraní: `app/src/lib/features/<funkce>/index.ts` exportuje `feature`
    (viz `features/types.ts`). Hlavní okno je najde samo a nabídne v nabídce Import,
    Export, Nástroje nebo jako tlačítko na kartě osoby; `+page.svelte` se nemění.
    Okno funkce dostane `app: AppApi` (otevřený rodokmen, vybraná osoba, `applyEdited`,
    `showTree`, `notify` …). Typy a popisky funkce patří do její složky,
  - testy ovládání: vlastní soubor `app/e2e/<funkce>.test.mjs` (vzor `about.test.mjs`,
    pomůcky v `helpers.mjs`).
- **Úpravy rodokmenu** jdou vždy přes `Store::edit(popis, |conn| …)`, aby fungovalo
  Zpět/Znovu a historie změn; popis kroku česky a se jménem osoby. V Tauri přes `mutate`.
- **Změny schématu databáze** (`store.rs`, `SCHEMA_VERSION`) a sdílených souborů
  (`model.rs`, `edit.rs`, `+page.svelte`, `PersonCardView.svelte`, `PersonEditor.svelte`,
  `types.ts`, `labels.ts`) jen malé a cílené; změnu schématu vždy s migrací a testem.
  Pokud blok potřebuje větší zásah do sdíleného souboru, udělá ho samostatným malým PR,
  který se spojí hned, a teprve na něm staví.
- **Větve a PR:** každý blok má vlastní větev `claude/<blok>` a menší PR do `main`
  (jeden PR = jedna ucelená část). Před spojením `main` vždy začlenit do větve
  (`git merge origin/main`, ne rebase sdílených větví) a nechat projít CI. Spojuje se
  squash merge. Konflikt ve sdíleném souboru se řeší ve prospěch obou změn, nikdy
  zahozením cizí.
- **Web a seznam funkcí** (`site/`, sekce „Co je nového“) upravuje jen správce `main`;
  PR jen v popisu uvede, co přibylo pro uživatele.

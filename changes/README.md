# Seznam změn po PR

PR, který přináší něco nového pro uživatele (funkce, viditelná oprava, změna chování),
přidá soubor `changes/<číslo PR>.txt`. Každý neprázdný řádek je jedna věta česky pro
uživatele, bez technických podrobností a čísla verze. Interní změny (CI, testy, refaktoring)
soubor nemají.

Po vydání verze automat (job `finish` v `.github/workflows/nightly.yml`,
`.github/scripts/changelog.mjs`) přesune řádky do `site/zmeny.html` pod číslo verze,
použije je jako poznámky v okně aktualizace a soubory smaže.

## Druh změny

Každý řádek může začínat předponou, podle které ho web zařadí do skupiny:
`Nová funkce: …`, `Vylepšení: …` (výchozí, když předpona chybí) nebo `Oprava: …`.
Web (`site/zmeny.js`) ukazuje jen 30 nejnovějších verzí, starší se rozbalí tlačítkem.

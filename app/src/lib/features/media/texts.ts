// Texty fotek, dokumentů a souborů (správce, detail, karta osoby, portrét).
import { localized, pluralCs } from "$lib/i18n";

export const tx = localized({
  cs: {
    menu: "Fotky a soubory",
    menuTitle: "Všechny fotky, dokumenty a soubory rodokmenu, chybějící soubory a záměna cest",
    /** Druh média, jednotné číslo (výběr druhu, sloupec v seznamu). */
    kinds: { photo: "Fotka", document: "Dokument", file: "Soubor", portrait: "Portrét" } as Record<string, string>,
    /** Nadpisy skupin na kartě osoby. */
    kindsPlural: { photo: "Fotky", document: "Dokumenty", file: "Další soubory" } as Record<string, string>,
    /** Řazení fotek na kartě osoby. */
    sorts: { own: "vlastní pořadí", title: "abecedně", year: "chronologicky", type: "podle typu" },
    /** Filtr v dialogu výběru souboru. */
    imagesFilter: "Obrázky",
    /** Médium bez názvu i roku. */
    untitled: "(bez názvu)",
    persons: (n: number) => `${n} ${pluralCs(n, "osoba", "osoby", "osob")}`,
    noPerson: "bez osoby",
    /** Výchozí název souboru při ukládání portrétu na disk. */
    portraitFile: "portrét",
    loading: "Načítám…",
    nothingMatches: "Nic nevyhovuje.",
    missingTitle: (path: string) => `Soubor chybí: ${path}`,
    /** Krátký štítek na náhledu a v seznamu. */
    missingShort: "soubor chybí",
    /** Náhled souboru bez přípony. */
    fileShort: "soubor",
    kind: "Druh",
    name: "Název",
    year: "Rok",
    comment: "Komentář",
    all: "vše",

    // Přiřazení souboru, který už v rodokmenu je.
    assignTitle: (name: string) => `Přiřadit osobě ${name}`,
    assignSearch: "Hledat podle názvu, roku, komentáře…",
    assignEmpty: "V rodokmenu zatím nejsou žádné další fotky ani soubory.",
    assign: "Přiřadit",
    assignN: (n: number) => `Přiřadit (${n})`,

    // Vložení nových souborů.
    insertToPerson: (name: string) => `Vložit k osobě ${name}`,
    insertToTree: "Vložit do rodokmenu",
    file: "Soubor",
    dontInsert: "Nevkládat",
    notImages: "Soubory, které nejsou obrázky, se zobrazí jako ikona a otevřou se v jiném programu.",
    embedOption: "Uložit do rodokmenu",
    embedHint: "(doporučeno: soubor se nikdy neztratí a přenese se s rodokmenem)",
    linkOption: "Jen odkaz na soubor na disku",
    linkHint: "(rodokmen zůstane menší, soubor ale nesmíte přesunout)",
    inserting: "Vkládám…",
    insert: "Vložit",
    insertN: (n: number) => `Vložit (${n})`,

    // Portrét v editoru osoby.
    portrait: "Portrét",
    newPortrait: "Nový portrét",
    noPortrait: "bez portrétu",
    pickImage: "Vybrat obrázek…",
    change: "Změnit…",
    fromTreePhotos: "Z fotek v rodokmenu…",
    remove: "Odebrat",
    saveToDisk: "Uložit na disk…",
    revert: "Vrátit původní",
    linkOnly: "jen odkazem",
    choosePortrait: "Vyberte fotku pro portrét",
    noImages: "V rodokmenu nejsou žádné obrázky.",

    // Fotky a dokumenty na kartě osoby.
    personHeading: "Fotky a dokumenty",
    sortLabel: "Řazení",
    sortTitle: "Řazení fotek a dokumentů",
    insertMore: "+ Vložit…",
    fromTree: "+ Z rodokmenu…",
    fromTreeTitle: "Přiřadit fotku nebo soubor, který už v rodokmenu je",
    dropHere: (name: string) => `Pusťte soubory pro vložení k osobě ${name}`,
    personsWithFile: "Počet osob s tímto souborem",
    personsWithPhoto: "Počet osob s touto fotkou",
    moveForward: "Posunout dopředu",
    moveBack: "Posunout dozadu",
    personEmpty: "Zatím žádné fotky ani dokumenty. Vložte je tlačítkem nebo přetáhněte soubory do okna.",

    // Detail souboru.
    detailFallback: "Soubor",
    openExternal: "Otevřít v programu pro prohlížení",
    previous: "Předchozí (←)",
    next: "Další (→)",
    open: "Otevřít",
    embedded: "uloženo v rodokmenu",
    missingPath: "Soubor chybí: ",
    linkPath: "Odkaz: ",
    findFile: "Najít soubor…",
    changePath: "Změnit cestu…",
    embedTitle: "Zkopíruje soubor do rodokmenu, pak už na disku nemusí být",
    embed: "Uložit do rodokmenu",
    personsN: (n: number) => `Osoby (${n})`,
    removeFromThis: "Odebrat od této osoby",
    portraitOf: (names: string) => `Portrét u: ${names}`,
    assignAnother: "+ Přiřadit další osobě",
    deleteAll: "Smazat úplně",
    removeFrom: (name: string) => `Odebrat od osoby ${name}`,
    discard: "Vrátit změny",
    relinkAsk: (found: number, from: string, to: string) =>
      `Ve stejném umístění se našlo dalších ${found} chybějících souborů.\n\nNahradit ve všech cestách k souborům\n${from}\nza\n${to}?`,
    relinkTitle: "Přepojit další soubory",
    replace: "Nahradit",
    /** Kolik osob soubor má (věta v otázce na smazání). */
    hasIt: (persons: string) => ` Má ji ${persons}.`,
    deleteAsk: (name: string, who: string) => `Smazat „${name}“ z celého rodokmenu?${who} Krok jde vrátit tlačítkem Zpět.`,
    delete: "Smazat",
    keep: "Ponechat",

    // Správce všech souborů rodokmenu.
    managerTitle: "Fotky a soubory v rodokmenu",
    filters: {
      all: "Vše",
      photo: "Fotky",
      document: "Dokumenty",
      file: "Další soubory",
      portrait: "Portréty",
      unused: "Bez osoby",
      linked: "Odkazované",
      missing: "Chybějící soubory",
    } as Record<string, string>,
    managerSearch: "Hledat název, rok, komentář, cestu…",
    insertFiles: "Vložit soubory…",
    replaceFrom: "Nahradit začátek cesty",
    /** „Nahradit začátek cesty … za …“ */
    replaceTo: "za",
    replaceExample: "např. /Users/jan/Rodokmen",
    replaceAll: "Hromadná záměna cest…",
    embedLinked: (n: number) => `Uložit odkazované do rodokmenu (${n})`,
    deleteUnused: (n: number) => `Smazat všechny bez osoby (${n})`,
    managerEmpty: "V rodokmenu zatím nejsou žádné fotky ani soubory.",
    /** Malý štítek u portrétu v seznamu. */
    portraitTag: "portrét",
    /** Sloupec stavu: soubor chybí / je jen odkazem. */
    missingTag: "chybí",
    linkTag: "odkaz",
    managerHint: "Kliknutím otevřete detail; šipkami ← → listujete.",
    pathsChanged: (n: number) => `Cesta změněna u ${n} ${pluralCs(n, "souboru", "souborů", "souborů")}.`,
    noPathMatches: "Žádná cesta nezačíná zadaným textem.",
    embedAsk: (n: number) =>
      `Uložit ${n} ${pluralCs(n, "odkazovaný soubor", "odkazované soubory", "odkazovaných souborů")} přímo do rodokmenu? Rodokmen se zvětší, ale soubory pak nebudou záviset na disku.`,
    embeddedN: (n: number) => `Do rodokmenu ${pluralCs(n, "uložen", "uloženy", "uloženo")} ${n} ${pluralCs(n, "soubor", "soubory", "souborů")}.`,
    deleteUnusedAsk: (n: number) =>
      `Smazat ${n} ${pluralCs(n, "fotku nebo soubor", "fotky a soubory", "fotek a souborů")}, ${pluralCs(n, "který", "které", "které")} nemá žádná osoba? Krok jde vrátit tlačítkem Zpět.`,
    deleteUnusedTitle: "Smazat nepoužívané",
  },
});

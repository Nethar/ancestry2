// Texty exportu webových stránek a výběru osob podle skupin (sdílí i export tabulky).
import { localized, pluralCs } from "$lib/i18n";

export const tx = localized({
  cs: {
    menu: "Webové stránky…",
    menuTitle: "Rodokmen jako webové stránky: seznamy, stránky osob, strom, místa, fotografie a statistika",
    title: "Webové stránky",
    /** Výchozí nadpis webu; parametr je název rodokmenu (může být prázdný). */
    defaultTitle: (name: string) => (name ? `Rodokmen – ${name}` : "Rodokmen"),
    preparing: "Připravuji náhled…",
    saving: "Ukládám…",
    folderDialog: "Složka pro webové stránky",
    zipFilter: "Archiv ZIP",
    sections: {
      hierarchy: "Rody (potomci po generacích)",
      table: "Tabulka osob",
      tree: "Interaktivní strom",
      places: "Místa s odkazy do map",
      statistics: "Statistika",
      photos: "Fotografie",
      documents: "Dokumenty",
      files: "Soubory a doklady",
    },
    saved: "Web je uložený.",
    contains: (people: number, media: number) =>
      `Obsahuje ${people} ${pluralCs(people, "osobu", "osoby", "osob")}` +
      (media ? ` a ${media} ${pluralCs(media, "soubor", "soubory", "souborů")} (fotografie a dokumenty)` : "") +
      ".",
    folderNote: "Stránky fungují i bez internetu. Na web je stačí nahrát celé složkou, třeba přes FTP.",
    zipNote: "Archiv ZIP stačí rozbalit na webovém hostingu nebo v počítači a otevřít soubor index.html.",
    heading: "Nadpis webu",
    intro: "Úvodní text",
    introPlaceholder: "Krátké představení rodu, odkud rodina pochází …",
    author: "Autor (v patičce)",
    optional: "nepovinné",
    theme: "Vzhled",
    maps: "Odkazy do map",
    mapsCz: "Mapy.com (Seznam)",
    mapsGoogle: "Google Mapy",
    mapsOsm: "OpenStreetMap",
    mapsNone: "bez odkazů",
    mainPerson: "Hlavní osoba",
    notChosen: "nevybraná",
    done: "hotovo",
    change: "změnit",
    clear: "zrušit",
    mainHint: "Od hlavní osoby začíná strom a seznam rodů. Bez ní se rody seřadí podle počtu potomků.",
    parts: "Části webu",
    personTree: "Předci na stránce osoby (tři generace)",
    birthSurnames: "V seznamech řadit podle rodného příjmení",
    privacy: "Ochrana soukromí",
    profile: "Profil",
    custom: "Vlastní nastavení",
    /** Záhlaví tabulky: Skrýt údaj | nikdy | u žijících | vždy. */
    hideField: "Skrýt údaj",
    hide: { never: "nikdy", living: "u žijících", always: "vždy" },
    omitLiving: "Žijící osoby na web vůbec nedávat",
    deadAfter100: "Osoby narozené před více než 100 lety brát jako zemřelé",
    summary: (people: number, living: number, pages: number, media: number) =>
      `Web bude mít ${people} ${pluralCs(people, "osobu", "osoby", "osob")}` +
      (living ? ` (z toho ${living} ${pluralCs(living, "žijící", "žijící", "žijících")})` : "") +
      `, ${pages} ${pluralCs(pages, "stránku", "stránky", "stránek")}` +
      (media
        ? ` a ${media} ${pluralCs(media, "fotografii nebo dokument", "fotografie a dokumenty", "fotografií a dokumentů")}`
        : "") +
      ".",
    openBrowser: "Otevřít v prohlížeči",
    finish: "Hotovo",
    preview: "Náhled v prohlížeči",
    saveZip: "Uložit jako ZIP…",
    saveFolder: "Uložit do složky…",

    // Výběr osob podle skupin.
    groupsLegend: "Osoby podle skupin",
    onlyThese: "jen tyto",
    omit: "vynechat",
    onlyGroup: (g: string) => `Jen skupina ${g}`,
    omitGroup: (g: string) => `Vynechat skupinu ${g}`,
    groupsHint: "Bez zaškrtnutí ve sloupci „jen tyto“ se exportují všechny osoby.",
  },
});

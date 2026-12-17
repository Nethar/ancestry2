// Texty exportu GEDCOM.
import { localized } from "$lib/i18n";

export const tx = localized({
  cs: {
    menu: "GEDCOM…",
    menuTitle: "Uložit rodokmen pro jiné programy (GEDCOM 5.5.1 nebo 7.0)",
    title: "Export GEDCOM",
    defaultName: "rodokmen",
    gedzipFilter: "Balíček GEDZIP",
    filesInPackage: (n: number) => `, ${n} souborů v balíčku`,
    filesBeside: (n: number) => `, ${n} souborů ve složce vedle`,
    saved: (people: number, families: number, files: string) => `Uloženo: ${people} osob, ${families} rodin${files}.`,
    intro: "GEDCOM je společný formát programů na rodokmeny. Exportují se osoby, jména, události, údaje, poznámky, prameny, rodiny, fotky a soubory.",
    version: "Verze",
    v551: "GEDCOM 5.5.1 – umí ho téměř každý program (doporučeno)",
    v70: "GEDCOM 7.0 – nejnovější verze",
    media: "Fotky a soubory",
    embedded: "soubory uložené přímo v rodokmenu",
    linked: "odkazy na soubory na disku",
    gedzip: "vše v jednom souboru (balíček GEDZIP .gdz)",
    gedzipHint: "GEDCOM i soubory budou v jednom balíčku.",
    folderHint: "Soubory se uloží do složky vedle souboru GEDCOM.",
    privateLiving: "u žijících osob jen jméno a vazby (ochrana soukromí)",
    saving: "Ukládám…",
    save: "Uložit…",
  },
});

// Texty importu GEDCOM.
import { localized } from "$lib/i18n";

export const tx = localized({
  cs: {
    menu: "GEDCOM…",
    menuTitle: "Načíst rodokmen z jiného programu (GEDCOM 5.5, 5.5.1, 7.0, GEDZIP)",
    title: "Import GEDCOM",
    allFiles: "Všechny soubory",
    loaded: (people: number, warnings: number) =>
      `Načteno ${people} osob. ${warnings ? `Upozornění: ${warnings} (v O rodokmenu). ` : ""}Uložte rodokmen tlačítkem Uložit.`,
    intro:
      "Načte rodokmen z jiného programu ve formátu GEDCOM (verze 5.5, 5.5.1 i 7.0, také balíček GEDZIP s fotkami). Otevře se jako nový rodokmen; původní soubor zůstane beze změny.",
    mediaAsLinks: "fotky a soubory jen jako odkazy na soubory na disku",
    keepIds: "převzít identifikátory osob ze souboru",
    loading: "Načítám…",
    choose: "Vybrat soubor…",
  },
});

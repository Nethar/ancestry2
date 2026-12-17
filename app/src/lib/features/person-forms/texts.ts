// Texty formulářů osob (PDF k tisku a ručnímu doplnění).
import { localized, pluralCs } from "$lib/i18n";

export const tx = localized({
  cs: {
    menu: "Formuláře osob (PDF)…",
    menuTitle: "Formulář s údaji osoby k tisku a ručnímu doplnění: pro vybranou osobu, pro všechny, pro málo vyplněné, nebo prázdný",
    /** Tlačítko na kartě osoby. */
    cardButton: "Formulář",
    cardButtonTitle: "Formulář s údaji osoby k tisku a ručnímu doplnění",
    title: "Formuláře osob",
    intro: "Formulář shrne údaje osoby na stránku A4. Chybějící údaje mají linku, takže je jde dopsat rukou, třeba při návštěvě příbuzných nebo v archivu.",
    forWhom: "Pro koho",
    selected: (name: string) => `Vybraná osoba${name ? `: ${name}` : ""}`,
    all: "Všechny osoby",
    /** Následuje pole s číslem a „% důležitých údajů“. */
    below: "Osoby, které mají vyplněno méně než",
    belowLabel: "Procento vyplněných údajů",
    belowUnit: "% důležitých údajů",
    blank: "Prázdný formulář k vyplnění",
    count: (n: number) => `Vytvoří se ${n} ${pluralCs(n, "formulář", "formuláře", "formulářů")}.`,
    none: "Žádná osoba nevyhovuje zadání.",
    saved: (pages: number) => `Uloženo ${pages} ${pluralCs(pages, "stránka", "stránky", "stránek")} formulářů.`,
    /** Názvy souborů PDF. */
    fileOne: (name: string) => `Formulář – ${name}`,
    fileBlank: "Prázdný formulář",
    fileAll: "Formuláře osob",
    pdfFilter: "Dokument PDF",
    savePdf: "Uložit PDF…",
    preparing: "Připravuji…",
    print: "Tisknout…",
  },
});

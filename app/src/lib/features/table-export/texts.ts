// Texty exportu osob do tabulky XLSX nebo CSV.
import { localized, pluralCs } from "$lib/i18n";

export const tx = localized({
  cs: {
    menu: "Tabulka (Excel, CSV)…",
    menuTitle: "Osoby do tabulky XLSX nebo CSV s volbou sloupců",
    title: "Export tabulky",
    xlsxFilter: "Sešit Excel (XLSX)",
    csvFilter: "Text oddělený středníky (CSV)",
    /** Název listu v sešitu, když rodokmen nemá název. */
    sheet: "Osoby",
    saved: (n: number) => `Tabulka uložena (${n} ${pluralCs(n, "osoba", "osoby", "osob")}).`,
    columns: "Sloupce",
    /** Rychlá volba sloupců: výchozí / všechny / žádné. */
    defaults: "výchozí",
    all: "všechny",
    none: "žádné",
    format: "Formát",
    delimiter: "Oddělovač",
    /** Oddělovač CSV; středník je obvyklý pro Excel v jazycích s desetinnou čárkou. */
    semicolon: "středník (Excel v češtině)",
    comma: "čárka",
    tab: "tabulátor",
    space: "mezera",
    header: "Názvy sloupců v prvním řádku",
    order: "Pořadí sloupců",
    moveLeft: "Posunout doleva",
    moveRight: "Posunout doprava",
    preview: (shown: number, total: number) =>
      `Náhled${total > shown ? ` prvních ${shown} ${pluralCs(shown, "řádku", "řádků", "řádků")}` : ""}, celkem ${total} ${pluralCs(total, "osoba", "osoby", "osob")}.`,
    pickColumn: "Vyberte alespoň jeden sloupec.",
    saving: "Ukládám…",
    save: "Uložit tabulku…",
  },
});

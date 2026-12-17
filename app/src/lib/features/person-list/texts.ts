// Texty seznamu osob (okno, PDF, tisk a soubor pro Excel).
import { localized, pluralCs } from "$lib/i18n";

export const tx = localized({
  cs: {
    menu: "Seznam osob po generacích",
    menuTitle: "Seznam osob po generacích, abecedně nebo chronologicky; tisk, PDF a Excel",
    title: "Seznam osob",
    columns: {
      ident: "ID",
      birth: "Narození",
      birth_place: "Místo narození",
      death: "Úmrtí",
      death_place: "Místo úmrtí",
      residence: "Bydliště",
      education: "Vzdělání",
      occupation: "Povolání",
    },
    /** Nadpis PDF a název souboru podle řazení. */
    titles: {
      generations: "Seznam osob po generacích",
      alphabetical: "Seznam osob abecedně",
      chronological: "Seznam osob chronologicky",
    },
    name: "Jméno",
    generation: "Generace",
    mainPerson: (name: string) => `Hlavní osoba: ${name}`,
    personCount: (n: number) => `Počet osob: ${n}`,
    sortLabel: "Řazení",
    /** Volby řazení v okně. */
    orders: { generations: "Po generacích", alphabetical: "Abecedně", chronological: "Chronologicky" },
    /** „Po generacích vzhledem k osobě [Jan Novák ▾]“ */
    relativeTo: "vzhledem k osobě",
    pick: "vybrat…",
    done: "Hotovo",
    columnsLabel: "Sloupce:",
    loading: "Načítám…",
    persons: (n: number) => `${n} ${pluralCs(n, "osoba", "osoby", "osob")}`,
    saveExcel: "Uložit pro Excel…",
    savePdf: "Uložit PDF…",
    print: "Tisk…",
  },
});

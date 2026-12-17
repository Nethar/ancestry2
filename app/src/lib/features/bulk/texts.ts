// Texty hromadného mazání a výběru osob (výběr používá i nový rodokmen z vybraných osob).
import { localized } from "$lib/i18n";

export const tx = localized({
  cs: {
    menu: "Hromadné mazání…",
    menuTitle: "Smazat více osob najednou (s výběrem předků, potomků, skupiny …)",
    title: "Hromadné mazání",
    deleted: (n: number) => `Smazáno osob: ${n}. Vrátit jde tlačítkem Zpět (↶).`,
    deleteSelected: (n: number) => `Smazat vybrané (${n})`,
    deleteQuestion: (n: number) => `Opravdu smazat ${n} vybraných osob?`,
    delete: "Smazat",
    selectAll: "Vybrat vše",
    selectNone: "Zrušit výběr",
    /** Obrátit výběr osob. */
    invert: "Obrátit",
    /** Následují tlačítka „předky“, „potomky“ … (4. pád). */
    addRelatives: "K vybraným přidat jejich",
    orGroup: "nebo skupinu",
    group: "Skupina",
    /** Přidat členy zvolené skupiny k výběru. */
    addGroup: "přidat",
    searchPerson: "Hledat osobu…",
    searchPersonLabel: "Hledat osobu",
    onlySelected: "jen vybrané",
    selected: (n: number, total: number) => `Vybráno: ${n} z ${total}`,
    people: "Osoby",
    nobody: "Nikdo.",
  },
});

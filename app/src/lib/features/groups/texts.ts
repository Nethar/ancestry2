// Texty správce skupin, filtru seznamu a skupin ve formuláři osoby.
import { localized } from "$lib/i18n";

export const tx = localized({
  cs: {
    menu: "Skupiny…",
    menuTitle: "Správce skupin: vytvořit, naplnit, hromadně vyplnit údaj, uzamknout",
    title: "Skupiny",
    groups: "Skupiny",
    noGroups: "Zatím žádné skupiny.",
    newName: "Název nové skupiny",
    create: "Vytvořit",
    renameLabel: "Nový název",
    copyLabel: "Název kopie",
    rename: "Přejmenovat",
    /** Tlačítko potvrzující kopii skupiny. */
    copyConfirm: "Zkopírovat",
    members: (n: number) => `členů: ${n}`,
    /** Tlačítko: vytvořit kopii skupiny. */
    copy: "Kopie",
    copyName: (name: string) => `${name} (kopie)`,
    clear: "Vyprázdnit",
    clearQuestion: "Vyprázdnit skupinu?",
    delete: "Smazat",
    deleteQuestion: "Smazat skupinu?",
    fillTitle: "Naplnit skupinu",
    allMen: "+ všichni muži",
    allWomen: "+ všechny ženy",
    surnameStarts: "Příjmení začíná na…",
    surnameStartsLabel: "Začátek příjmení",
    /** Přidá osoby s příjmením začínajícím na zadaný text. */
    addSurname: "+ přidat",
    /** Následují tlačítka „předky“, „potomky“ … (4. pád). */
    addRelatives: "Ke členům přidat jejich",
    invert: "Obrátit výběr",
    invertTitle: "Členy se stanou všichni, kdo dosud nebyli, a dosavadní členové vypadnou",
    memberCount: (n: number) => `Počet členů skupiny: ${n}.`,
    lockedCount: (n: number) => `Uzamčeno osob: ${n}.`,
    unlockedCount: (n: number) => `Odemčeno osob: ${n}.`,
    fieldTitle: "Hromadně vyplnit údaj",
    field: "Údaj",
    fieldText: "Text",
    fieldTextLabel: "Vyplnit text",
    target: "Komu",
    targetGroup: "členům skupiny",
    targetAll: "všem osobám",
    fillButton: "Vyplnit",
    /** Vysvětlení pod formulářem: field je název údaje malým písmem. */
    fillHint: (field: string, value: string, all: boolean) =>
      `Vyplní ${field} „${value || "…"}“ ${all ? "všem osobám" : "všem členům skupiny"}. ` +
      "Bydliště, vzdělání a povolání se přidají jako další záznam. Uzamčené osoby se nezmění. Jde vrátit tlačítkem Zpět.",
    changed: (n: number) => `Změněno osob: ${n}.`,
    skippedLocked: (n: number) => `Uzamčené osoby beze změny: ${n}.`,
    skippedLiving: (n: number) => `Žijícím osobám se místo úmrtí a pohřbení nevyplňuje: ${n}.`,
    lockTitle: "Uzamknout",
    lockAll: "Uzamknout všechny členy",
    unlockAll: "Odemknout všechny členy",
    searchPerson: "Hledat osobu…",
    searchPersonLabel: "Hledat osobu",
    onlyMembers: "jen členové",
    people: "Osoby",
    nobody: "Nikdo.",
    intro: "Vytvořte skupinu. Skupiny slouží k výběru osob pro filtr seznamu, hromadné úpravy a mazání.",
    /** Filtr nad seznamem osob: „Zobrazit [všechny osoby]“. */
    show: "Zobrazit",
    filterTitle: "Které osoby ukázat v seznamu",
    filterLabel: "Filtr seznamu",
    allPeople: "všechny osoby",
    /** Osoby bez rodičů, partnerů i dětí. */
    unconnected: "nepřipojené osoby",
    addedToGroup: (name: string) =>
      `Osoba se přidá do skupiny „${name}“, kterou máte vybranou v seznamu osob. Pokud nemá, zrušte zaškrtnutí.`,
  },
});

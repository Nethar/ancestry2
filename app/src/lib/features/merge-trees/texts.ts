// Texty spojení dvou rodokmenů.
import { localized, pluralCs } from "$lib/i18n";

export const tx = localized({
  cs: {
    menu: "Spojit s jiným rodokmenem…",
    menuTitle: "Připojí osoby, svazky, fotky a soubory z jiného rodokmenu; shodné osoby se spojí",
    title: "Spojit s jiným rodokmenem",
    titleWith: (name: string) => `Spojit s rodokmenem ${name}`,
    /** Filtr v dialogu výběru souboru. */
    fileFilter: "Rodokmeny Ancestry",
    wrongPassword: "Heslo nesouhlasí.",
    /** Důvod shody, když ji uživatel určil sám. */
    manual: "označeno ručně",
    done: (merged: number, added: number, families: number, media: number, same: number) =>
      `Spojeno: ${merged} ${pluralCs(merged, "shodná osoba", "shodné osoby", "shodných osob")}, ` +
      `${added} ${pluralCs(added, "nová", "nové", "nových")}, ` +
      `${families} ${pluralCs(families, "svazek", "svazky", "svazků")}, ` +
      `${media} ${pluralCs(media, "nový soubor", "nové soubory", "nových souborů")}` +
      (same ? ` (${same} ${pluralCs(same, "stejný se nezdvojil", "stejné se nezdvojily", "stejných se nezdvojilo")})` : "") +
      ". Celé spojení jde vrátit tlačítkem Zpět.",
    intro:
      "Osoby, svazky, fotky a soubory z jiného rodokmenu se připojí k tomuto. Shodné osoby program " +
      "rozpozná sám, můžete je ale opravit. Kde se údaje liší, vyberete správný. Druhý rodokmen se nezmění " +
      "a celé spojení jde vrátit tlačítkem Zpět.",
    sameIdent: "Osoby se stejným ID považovat za shodné, když souhlasí aspoň jméno nebo příjmení",
    passwordProtected: "Rodokmen je chráněný heslem:",
    open: "Otevřít",
    summary: (name: string, persons: number, families: number, media: number) =>
      `V rodokmenu ${name} je ${persons} ${pluralCs(persons, "osoba", "osoby", "osob")}, ` +
      `${families} ${pluralCs(families, "svazek", "svazky", "svazků")} a ` +
      `${media} ${pluralCs(media, "fotka nebo soubor", "fotky a soubory", "fotek a souborů")}.`,
    /** Následuje tučné číslo. */
    willMerge: (n: number) => ` ${pluralCs(n, "osoba se spojí se shodnou", "osoby se spojí se shodnými", "osob se spojí se shodnými")}, `,
    willAdd: (n: number) => ` ${pluralCs(n, "přibude", "přibudou", "přibude")}.`,
    tabAll: (n: number) => `Všechny (${n})`,
    tabMatched: (n: number) => `Spojované (${n})`,
    tabSingle: (n: number) => `Samostatné (${n})`,
    search: "Hledat…",
    rematchTitle: "Znovu rozpoznat shodné osoby",
    rematch: "shoda podle ID",
    otherColumn: (name: string) => `Osoba v rodokmenu ${name}`,
    thisColumn: "Shodná osoba v tomto rodokmenu",
    parents: (names: string) => `rodiče ${names}`,
    id: (ident: string) => `ID ${ident}`,
    newPerson: "přibude jako nová osoba",
    notSameTitle: "Nejde o stejnou osobu",
    notSame: "Jiná osoba",
    change: "Změnit…",
    sameAs: "Shodná s…",
    nobody: "Nikdo nevyhovuje.",
    noConflicts: "U shodných osob se žádné údaje neliší. Chybějící údaje se doplní z druhého rodokmenu.",
    conflictsIntro: "Tyto údaje se u shodných osob liší. Vyberte správné; chybějící údaje se doplní samy.",
    allThis: "vše z tohoto",
    allOther: (name: string) => `vše z rodokmenu ${name}`,
    portraitThis: "Portrét v tomto rodokmenu",
    portraitOther: "Portrét v druhém rodokmenu",
    /** Volba hodnoty z tohoto (otevřeného) rodokmenu. */
    thisTree: "tento",
    image: "(obrázek)",
    otherTree: "Jiný rodokmen",
    backToPersons: "← Shodné osoby",
    loading: "Načítám…",
    pick: "Vybrat rodokmen…",
    next: "Pokračovat",
    merging: "Spojuji…",
    merge: "Spojit rodokmeny",
    sameFor: (name: string) => `Shodná osoba pro ${name}`,
    markSame: "Označit jako shodnou",
  },
});

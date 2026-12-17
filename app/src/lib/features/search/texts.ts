// Texty hledání a společné popisky polí (používají je i skupiny, hromadné mazání a kontrola).
import { localized } from "$lib/i18n";

export const tx = localized({
  cs: {
    menu: "Hledat…",
    menuTitle: "Rozšířené hledání ve zvolených údajích a v datech",
    title: "Hledat",
    /** Záložky: hledání slov / hledání v datech. */
    tabText: "Slova",
    tabDate: "Data",
    textPlaceholder: "Hledaná slova (např. kovář Třebíč)",
    textLabel: "Hledaná slova",
    search: "Hledat",
    textHint: "Hledá se bez ohledu na velká písmena a diakritiku. Při více slovech musí osoba obsahovat všechna.",
    selectAll: "Vybrat vše",
    selectNone: "Zrušit výběr",
    modeLabel: "Jak hledat",
    /** Jak porovnat datum. */
    exact: "přesně",
    between: "od – do",
    after: "po (včetně)",
    before: "před (včetně)",
    datePlaceholder: "např. 12.3.1890, 3.1890, 1890",
    date: "Datum",
    /** Pole „do“ u rozsahu dat. */
    to: "do",
    dateTo: "Datum do",
    dateHint: "Neúplná a přibližná data (jen rok, „okolo 1890“) vyhovují, když se mohou s hledaným datem překrývat.",
    found: (n: number) => `Nalezeno: ${n}`,
    shownFirst: (n: number) => `(zobrazeno prvních ${n})`,
    showCard: "Zobrazit kartu osoby",
    noMatch: "Nikdo nevyhovuje.",
    /** Skupiny polí pro hledání slov. */
    groups: {
      name: "Jméno",
      lifeEvents: "Narození a úmrtí",
      marriage: "Sňatek",
      life: "Život",
      other: "Ostatní",
    } as Record<string, string>,
    /** Pole, ve kterých se hledá (a ve výsledcích „kde se našlo“). */
    fields: {
      given: "Jméno",
      surname: "Příjmení",
      birth_surname: "Rodné příjmení",
      titles: "Tituly",
      ident: "ID",
      birth_place: "Místo narození",
      baptism_place: "Místo křtu",
      /** Kmotr a kmotra (množné číslo). */
      godparents: "Kmotři",
      death_place: "Místo úmrtí",
      burial_place: "Místo pohřbení",
      death_cause: "Příčina úmrtí",
      marriage_place: "Místo sňatku",
      officiant: "Oddávající",
      witnesses: "Svědci",
      residence: "Bydliště",
      education: "Vzdělání",
      occupation: "Povolání",
      religion: "Vyznání",
      nationality: "Národnost",
      citizenship: "Státní občanství",
      contacts: "Kontakty",
      custom: "Vlastní údaje",
      notes: "Poznámky",
      registry: "Matriky",
      // data událostí
      birth: "Narození",
      baptism: "Křest",
      death: "Úmrtí",
      burial: "Pohřeb",
      marriage: "Sňatek",
      divorce: "Rozvod",
    } as Record<string, string>,
    /** Rozšíření výběru o příbuzné: „přidat předky“ (4. pád). */
    expands: {
      ancestors: "předky",
      descendants: "potomky",
      partners: "partnery",
      siblings: "sourozence",
    } as Record<string, string>,
    /** Hromadné vyplnění údaje ve skupině; „(přidat)“ = přidá další položku, nepřepíše. */
    fill: {
      birth_place: "Místo narození",
      death_place: "Místo úmrtí",
      burial_place: "Místo pohřbení",
      residence: "Bydliště (přidat)",
      education: "Vzdělání (přidat)",
      occupation: "Povolání (přidat)",
      religion: "Vyznání",
      nationality: "Národnost",
      citizenship: "Státní občanství",
    } as Record<string, string>,
    /** Totéž malým písmem do věty „Vyplnit … u členů skupiny“. */
    fillLower: {
      birth_place: "místo narození",
      death_place: "místo úmrtí",
      burial_place: "místo pohřbení",
      residence: "bydliště",
      education: "vzdělání",
      occupation: "povolání",
      religion: "vyznání",
      nationality: "národnost",
      citizenship: "státní občanství",
    } as Record<string, string>,
    /** Druhy nálezů kontroly rodokmenu. */
    issues: {
      date: "Zápis data",
      life: "Údaje osoby",
      parents: "Rodiče a děti",
      union: "Svazky",
      name: "Jméno",
      duplicate: "Možné duplicity",
      cycle: "Chybné propojení",
    } as Record<string, string>,
  },
});

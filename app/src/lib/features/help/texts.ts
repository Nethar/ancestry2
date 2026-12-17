// Texty nápovědy a tipů (čeština je zdroj, ostatní jazyky viz CLAUDE.md, Překlady).
import { language, localized, type Lang } from "$lib/i18n";

export const tx = localized({
  cs: {
    helpMenu: "Nápověda (F1)",
    helpTitle: "Nápověda k programu na webu; klávesa F1 otevře nápovědu k právě otevřenému oknu",
    tipMenu: "Tip dne…",
    tipMenuTitle: "Užitečné rady k programu",
    tipTitle: "Tip dne",
    tipCounter: (n: number, total: number) => `Tip ${n} z ${total}`,
    showAtStart: "Zobrazovat tipy při spuštění",
    previous: "← Předchozí",
    next: "Další tip →",
    close: "Zavřít",
    moreHelp: "Celá nápověda",
  },
});

/** Tipy dne: krátké rady k věcem, které nejsou na první pohled vidět. */
const tipsCs: string[] = [
  "Klávesa F1 otevře nápovědu k oknu, se kterým právě pracujete.",
  "Rodokmen ve formátu Ancestry 2 se ukládá sám: každá změna se hned zapíše. Značka ✓ Uloženo v liště to potvrzuje.",
  "Každou úpravu vrátíte tlačítkem ↶ nebo zkratkou Ctrl Z (na Macu ⌘ Z), i smazání osoby. Celý seznam kroků ukáže tlačítko Historie.",
  "Program rodokmen průběžně zálohuje. Zálohy najdete v panelu O rodokmenu a z kterékoli se dá rodokmen obnovit.",
  "Při hledání osoby nezáleží na diakritice: „dolezal“ najde i Doležala. Do hledání skočíte zkratkou Ctrl F (⌘ F).",
  "Klávesami Alt ← a Alt → se vracíte po osobách, které jste prošli, jako v prohlížeči.",
  "Datum můžete zapsat i přibližně: „okolo 1890“, „před 1890“, „mezi 1880 a 1890“ nebo jen „3.1890“.",
  "Při psaní místa program nabízí místa, která už v rodokmenu jsou, takže se stejné místo nepíše pokaždé jinak.",
  "Přidáte-li dítě nebo manželku, příjmení se předvyplní podle rodiny (Novák → Nováková).",
  "Formulář osoby upozorní na data, která nedávají smysl, třeba úmrtí před narozením nebo matku mladší než dítě.",
  "Rodokmeny z Ancestry 1 (.rodz, .rodx, .rod) otevřete přímo. Převedou se v paměti a původní soubor zůstane beze změny.",
  "Rodokmen můžete chránit heslem (Nástroje → Heslo k rodokmenu). Zašifruje se celý i se zálohami. Zapomenuté heslo ale nejde obnovit.",
  "Dvojklikem na soubor rodokmenu v průzkumníku nebo ve Finderu se otevře v už spuštěném programu.",
  "Fotky a dokumenty stačí přetáhnout myší do okna programu a připojí se k vybrané osobě.",
  "Strom předků, potomků i příbuzenstva se dá posouvat myší, přibližovat kolečkem a vytisknout nebo uložit jako PDF.",
  "Uložené zobrazení si pamatuje rozložení stromu: boxy můžete přesouvat, doplnit čáry a komentáře.",
  "Okno Příbuzní a vztahy najde, jak jsou spřízněné libovolné dvě osoby.",
  "Export → Webové stránky vytvoří stránky rodokmenu, které fungují i bez internetu. Žijícím osobám skryje údaje podle zvolené ochrany soukromí.",
  "Export → Tabulka uloží osoby do Excelu nebo CSV a sloupce si vyberete sami.",
  "GEDCOM je společný formát programů pro rodokmeny. Ancestry 2 ho umí načíst i uložit (verze 5.5.1 i 7.0).",
];

/**
 * Tipy dne v dalších jazycích: celý seznam (ve stejném pořadí jako čeština).
 * Jazyk bez seznamu ukáže tipy česky.
 */
const tipsByLang: Partial<Record<Lang, string[]>> = {};

/** Tipy dne v jazyce rozhraní. */
export function tips(): string[] {
  return tipsByLang[language()] ?? tipsCs;
}

/**
 * Kotvy stránky nápovědy podle titulku otevřeného okna (začátek titulku).
 * Nápověda na webu je česká a kotvy počítají s českými titulky oken.
 */
export const helpAnchors: [string, string][] = [
  ["Upravit osobu", "upravy"],
  ["Nová osoba", "upravy"],
  ["Svazek", "pribuzni"],
  ["Příbuzní a vztahy", "vztahy"],
  ["Historie změn", "zpet"],
  ["Zálohy rodokmenu", "zalohy"],
  ["Rodokmen je poškozený", "zalohy"],
  ["Heslo k rodokmenu", "heslo"],
  ["Nastavení", "nastaveni"],
  ["Tisk a export stromu", "tisk"],
  ["Import GEDCOM", "gedcom"],
  ["Export GEDCOM", "gedcom"],
  ["Webové stránky", "web"],
  ["Export tabulky", "tabulka"],
  ["Fotky a soubory", "fotky"],
  ["Vložit", "fotky"],
  ["Přiřadit osobě", "fotky"],
  ["Přidat osobu do zobrazení", "zobrazeni"],
  ["Aktualizace", "instalace"],
  ["Změna identifikátoru", "upravy"],
  ["Upravit komentář", "zobrazeni"],
  ["Nový komentář", "zobrazeni"],
  ["Formuláře osob", "tisk"],
  ["Hledat", "prehledy"],
  ["Hromadné mazání", "prehledy"],
  ["Nový rodokmen z vybraných osob", "prehledy"],
  ["Skupiny", "prehledy"],
  ["Seznam osob", "prehledy"],
  ["Statistika", "prehledy"],
  ["Výročí", "prehledy"],
  ["Kalkulačka dat", "datum"],
  ["Spojit s", "prehledy"],
  ["Shodná osoba", "prehledy"],
  ["Kontrola rodokmenu", "kontrola"],
  ["Názvy vlastních údajů", "upravy"],
];

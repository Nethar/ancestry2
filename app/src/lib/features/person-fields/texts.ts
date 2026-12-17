// Texty karty a formuláře osoby: vlastní údaje, období, ukládání poznámek, šířka panelu.
import { localized } from "$lib/i18n";

export const tx = localized({
  cs: {
    menu: "Názvy vlastních údajů",
    menuTitle: "Pojmenovat vlastní údaje osob (např. Výška, Číslo hrobu)",
    title: "Názvy vlastních údajů",
    hint: "Vlastní údaje si můžete pojmenovat podle sebe (např. Výška, Číslo hrobu). Název platí pro všechny osoby rodokmenu.",
    customField: (n: number) => `Vlastní údaj ${n}`,
    unnamed: "bez názvu",
    /** Nadpisy seznamů období ve formuláři osoby. */
    periods: { residence: "Bydliště", education: "Vzdělání", occupation: "Zaměstnání" } as Record<string, string>,
    /** Hlavní pole řádku období. */
    mainPlaceholder: { residence: "Místo", education: "Škola, obor", occupation: "Povolání" } as Record<string, string>,
    /** Druhé pole řádku období. */
    secondPlaceholder: {
      residence: "Poznámka (ulice, č. p.)",
      education: "Místo",
      occupation: "Místo, zaměstnavatel",
    } as Record<string, string>,
    add: "+ Přidat",
    primaryTitle: "Hlavní položka (zobrazí se na kartě a ve stromech)",
    primary: "Hlavní",
    /** Začátek a konec období. */
    from: "od",
    to: "do",
    fromLabel: "Od",
    toLabel: "Do",
    moveUp: "Posunout výš",
    moveDown: "Posunout níž",
    remove: "Odebrat",
    /** Uložení poznámek z karty do textového souboru. */
    saveTitle: "Uložit text do souboru",
    save: "Uložit do souboru…",
    textFilter: "Text",
    /** Táhlo mezi panely. */
    panelWidth: "Šířka panelu",
    splitterTitle: "Táhnutím změníte šířku, dvojklikem vrátíte výchozí",
  },
});

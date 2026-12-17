// Texty kontroly celého rodokmenu.
import { localized, pluralCs } from "$lib/i18n";

export const tx = localized({
  cs: {
    menu: "Kontrola rodokmenu…",
    menuTitle: "Najde nesmyslná data a časové rozpory v celém rodokmenu",
    title: "Kontrola rodokmenu",
    checking: "Kontroluji…",
    allOk: "✓ V rodokmenu se nenašly žádné rozpory.",
    found: (issues: number, people: number) =>
      `Nalezeno upozornění: ${issues} u ${people} ${pluralCs(people, "osoby", "osob", "osob")}.`,
    kindLabel: "Druh upozornění",
    allKinds: "všechny druhy",
    showCard: "Zobrazit kartu osoby",
    hint:
      "Kontrolují se data událostí, věk při narození dětí a sňatku, úmrtí před narozením, osoby bez jména, " +
      "možné duplicity a chybné propojení předků. Přibližná data se berou v úvahu.",
    again: "Zkontrolovat znovu",
  },
});

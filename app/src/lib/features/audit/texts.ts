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
  sk: {
    menu: "Kontrola rodokmeňa…",
    menuTitle: "Nájde nezmyselné dátumy a časové rozpory v celom rodokmeni",
    title: "Kontrola rodokmeňa",
    checking: "Kontrolujem…",
    allOk: "✓ V rodokmeni sa nenašli žiadne rozpory.",
    found: (issues, people) => `Nájdené upozornenia: ${issues} pri ${people} ${pluralCs(people, "osobe", "osobách", "osobách")}.`,
    kindLabel: "Druh upozornenia",
    allKinds: "všetky druhy",
    showCard: "Zobraziť kartu osoby",
    hint:
      "Kontrolujú sa dátumy udalostí, vek pri narodení detí a pri sobáši, úmrtie pred narodením, osoby bez mena, " +
      "možné duplicity a chybné prepojenie predkov. Približné dátumy sa berú do úvahy.",
    again: "Skontrolovať znova",
  },
  en: {
    menu: "Check the tree…",
    menuTitle: "Finds impossible dates and timeline conflicts across the whole tree",
    title: "Tree check",
    checking: "Checking…",
    allOk: "✓ No problems were found in the tree.",
    found: (issues, people) => `Found ${issues} ${issues === 1 ? "warning" : "warnings"} for ${people} ${people === 1 ? "person" : "people"}.`,
    kindLabel: "Type of warning",
    allKinds: "all types",
    showCard: "Show person",
    hint:
      "Checks event dates, age at the birth of children and at marriage, death before birth, people without a name, " +
      "possible duplicates and ancestors linked in a loop. Approximate dates are taken into account.",
    again: "Check again",
  },
  de: {
    menu: "Stammbaum prüfen…",
    menuTitle: "Findet unsinnige Daten und zeitliche Widersprüche im ganzen Stammbaum",
    title: "Stammbaumprüfung",
    checking: "Wird geprüft…",
    allOk: "✓ Im Stammbaum wurden keine Widersprüche gefunden.",
    found: (issues, people) => `Gefundene Hinweise: ${issues} bei ${people} ${people === 1 ? "Person" : "Personen"}.`,
    kindLabel: "Art des Hinweises",
    allKinds: "alle Arten",
    showCard: "Personenblatt anzeigen",
    hint:
      "Geprüft werden die Daten der Ereignisse, das Alter bei der Geburt der Kinder und bei der Heirat, Tod vor der Geburt, Personen ohne Namen, " +
      "mögliche Doppeleinträge und fehlerhafte Verknüpfungen der Vorfahren. Ungefähre Daten werden berücksichtigt.",
    again: "Erneut prüfen",
  },
  fr: {
    menu: "Vérifier l’arbre…",
    menuTitle: "Repère les dates incohérentes et les contradictions chronologiques dans tout l’arbre",
    title: "Vérification de l’arbre",
    checking: "Vérification…",
    allOk: "✓ Aucune incohérence n’a été trouvée dans l’arbre.",
    found: (issues, people) => `Avertissements : ${issues} pour ${people} ${people > 1 ? "personnes" : "personne"}.`,
    kindLabel: "Type d’avertissement",
    allKinds: "tous les types",
    showCard: "Afficher la fiche",
    hint:
      "Sont vérifiés : les dates des événements, l’âge à la naissance des enfants et au mariage, un décès avant la naissance, les personnes sans nom, " +
      "les doublons possibles et les liens erronés entre ancêtres. Les dates approximatives sont prises en compte.",
    again: "Vérifier à nouveau",
  },
});

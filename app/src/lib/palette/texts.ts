// Texty rychlého skoku (Ctrl+K / ⌘K).
import { localized } from "$lib/i18n";

export const tx = localized({
  cs: {
    placeholder: "Najít osobu nebo funkci…",
    people: "Osoby",
    features: "Funkce",
    recent: "Naposledy otevřené",
    none: "Nic nenalezeno",
    hint: (mod: string) => `↑↓ vybrat · Enter otevřít · ${mod}+Enter strom od osoby · Esc zavřít`,
  },
  sk: {
    placeholder: "Nájsť osobu alebo funkciu…",
    people: "Osoby",
    features: "Funkcie",
    recent: "Naposledy otvorené",
    none: "Nič sa nenašlo",
    hint: (mod: string) => `↑↓ vybrať · Enter otvoriť · ${mod}+Enter strom od osoby · Esc zavrieť`,
  },
  en: {
    placeholder: "Find a person or a feature…",
    people: "People",
    features: "Features",
    recent: "Recently opened",
    none: "Nothing found",
    hint: (mod: string) => `↑↓ select · Enter open · ${mod}+Enter tree from person · Esc close`,
  },
  de: {
    placeholder: "Person oder Funktion suchen…",
    people: "Personen",
    features: "Funktionen",
    recent: "Zuletzt geöffnet",
    none: "Nichts gefunden",
    hint: (mod: string) => `↑↓ auswählen · Enter öffnen · ${mod}+Enter Baum ab Person · Esc schließen`,
  },
  pl: {
    placeholder: "Znajdź osobę lub funkcję…",
    people: "Osoby",
    features: "Funkcje",
    recent: "Ostatnio otwierane",
    none: "Nic nie znaleziono",
    hint: (mod: string) => `↑↓ wybierz · Enter otwórz · ${mod}+Enter drzewo od osoby · Esc zamknij`,
  },
  fr: {
    placeholder: "Trouver une personne ou une fonction…",
    people: "Personnes",
    features: "Fonctions",
    recent: "Ouverts récemment",
    none: "Aucun résultat",
    hint: (mod: string) => `↑↓ choisir · Entrée ouvrir · ${mod}+Entrée arbre de la personne · Échap fermer`,
  },
  pt: {
    placeholder: "Encontrar pessoa ou função…",
    people: "Pessoas",
    features: "Funções",
    recent: "Abertos recentemente",
    none: "Nada encontrado",
    hint: (mod: string) => `↑↓ escolher · Enter abrir · ${mod}+Enter árvore da pessoa · Esc fechar`,
  },
});

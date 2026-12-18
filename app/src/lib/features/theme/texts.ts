// Texty oddílu „Vzhled“ v okně Nastavení.
import { localized } from "$lib/i18n";

export const tx = localized({
  cs: {
    // ukázkové jméno v náhledu motivu
    sample: "Jan Novák",
    title: "Vzhled",
    names: { default: "Výchozí", kronika: "Rodinná kronika", citelny: "Čitelný" },
    hints: {
      default: "Čistý a světlý",
      kronika: "Teplý papírový tón, jména patkovým písmem",
      citelny: "Větší písmo a vysoký kontrast",
    },
    darkHint: "Světlá nebo tmavá podoba se řídí nastavením systému.",
  },
  sk: {
    sample: "Ján Novák",
    title: "Vzhľad",
    names: { default: "Predvolený", kronika: "Rodinná kronika", citelny: "Čitateľný" },
    hints: {
      default: "Čistý a svetlý",
      kronika: "Teplý papierový tón, mená pätkovým písmom",
      citelny: "Väčšie písmo a vysoký kontrast",
    },
    darkHint: "Svetlá alebo tmavá podoba sa riadi nastavením systému.",
  },
  en: {
    sample: "John Smith",
    title: "Appearance",
    names: { default: "Default", kronika: "Family chronicle", citelny: "High legibility" },
    hints: {
      default: "Clean and light",
      kronika: "Warm paper tones, names in a serif typeface",
      citelny: "Larger text and high contrast",
    },
    darkHint: "Light or dark mode follows your system setting.",
  },
  de: {
    sample: "Hans Müller",
    title: "Darstellung",
    names: { default: "Standard", kronika: "Familienchronik", citelny: "Gut lesbar" },
    hints: {
      default: "Klar und hell",
      kronika: "Warmer Papierton, Namen in Serifenschrift",
      citelny: "Größere Schrift und hoher Kontrast",
    },
    darkHint: "Helle oder dunkle Darstellung richtet sich nach der Systemeinstellung.",
  },
  pl: {
    sample: "Jan Kowalski",
    title: "Wygląd",
    names: { default: "Domyślny", kronika: "Kronika rodzinna", citelny: "Czytelny" },
    hints: {
      default: "Czysty i jasny",
      kronika: "Ciepły odcień papieru, imiona czcionką szeryfową",
      citelny: "Większa czcionka i wysoki kontrast",
    },
    darkHint: "Jasny lub ciemny wygląd zależy od ustawień systemu.",
  },
  fr: {
    sample: "Jean Dupont",
    title: "Apparence",
    names: { default: "Par défaut", kronika: "Chronique familiale", citelny: "Haute lisibilité" },
    hints: {
      default: "Clair et épuré",
      kronika: "Tons papier chaleureux, noms en caractères à empattements",
      citelny: "Texte plus grand et contraste élevé",
    },
    darkHint: "Le mode clair ou sombre suit le réglage du système.",
  },
  pt: {
    sample: "João Silva",
    title: "Aspeto",
    names: { default: "Predefinido", kronika: "Crónica de família", citelny: "Alta legibilidade" },
    hints: {
      default: "Limpo e claro",
      kronika: "Tons de papel quentes, nomes em letra serifada",
      citelny: "Letra maior e contraste elevado",
    },
    darkHint: "O modo claro ou escuro segue a definição do sistema.",
  },
});

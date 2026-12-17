// Texty zvýraznění příbuzných v seznamu osob.
import { localized } from "$lib/i18n";

export const tx = localized({
  cs: {
    toggle: "zvýraznit příbuzné vybrané osoby",
    color: (label: string) => `Barva: ${label}`,
    resetColors: "výchozí barvy",
    /** Popisky barev (množné číslo). */
    groups: { parent: "rodiče", partner: "partneři", sibling: "sourozenci", child: "děti" } as Record<string, string>,
    /** Bublina u osoby v seznamu (jednotné číslo). */
    single: { parent: "rodič", partner: "partner", sibling: "sourozenec", child: "dítě" } as Record<string, string>,
  },
  sk: {
    toggle: "zvýrazniť príbuzných vybranej osoby",
    color: (label) => `Farba: ${label}`,
    resetColors: "predvolené farby",
    groups: { parent: "rodičia", partner: "partneri", sibling: "súrodenci", child: "deti" },
    single: { parent: "rodič", partner: "partner", sibling: "súrodenec", child: "dieťa" },
  },
  en: {
    toggle: "highlight the selected person's relatives",
    color: (label) => `Colour: ${label}`,
    resetColors: "default colours",
    groups: { parent: "parents", partner: "partners", sibling: "siblings", child: "children" },
    single: { parent: "parent", partner: "partner", sibling: "sibling", child: "child" },
  },
  de: {
    toggle: "Verwandte der gewählten Person hervorheben",
    color: (label) => `Farbe: ${label}`,
    resetColors: "Standardfarben",
    groups: { parent: "Eltern", partner: "Partner", sibling: "Geschwister", child: "Kinder" },
    single: { parent: "Elternteil", partner: "Partner", sibling: "Geschwister", child: "Kind" },
  },
  fr: {
    toggle: "mettre en évidence la parenté de la personne choisie",
    color: (label) => `Couleur : ${label}`,
    resetColors: "couleurs par défaut",
    groups: { parent: "parents", partner: "conjoints", sibling: "frères et sœurs", child: "enfants" },
    single: { parent: "parent", partner: "conjoint", sibling: "frère ou sœur", child: "enfant" },
  },
  pl: {
    toggle: "wyróżnij krewnych zaznaczonej osoby",
    color: (label) => `Kolor: ${label}`,
    resetColors: "domyślne kolory",
    groups: { parent: "rodzice", partner: "partnerzy", sibling: "rodzeństwo", child: "dzieci" },
    single: { parent: "rodzic", partner: "partner", sibling: "rodzeństwo", child: "dziecko" },
  },
  pt: {
    toggle: "destacar os parentes da pessoa selecionada",
    color: (label) => `Cor: ${label}`,
    resetColors: "cores predefinidas",
    groups: { parent: "pais", partner: "cônjuges", sibling: "irmãos", child: "filhos" },
    single: { parent: "pai/mãe", partner: "cônjuge", sibling: "irmão/irmã", child: "filho/filha" },
  },
});

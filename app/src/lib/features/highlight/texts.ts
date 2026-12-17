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
});

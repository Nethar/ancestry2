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
});

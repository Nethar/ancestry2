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
});

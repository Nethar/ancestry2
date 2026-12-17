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
  },  pl: {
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

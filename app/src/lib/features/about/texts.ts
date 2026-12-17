// Texty okna O programu.
import { localized } from "$lib/i18n";

export const tx = localized({
  cs: {
    menu: "O programu",
    menuTitle: "Verze, autor a licence",
    title: "O programu",
    version: (v: string) => `verze ${v}`,
    /** Jméno autora se nepřekládá. */
    about: "Program pro rodokmeny. Autor: Martin „Nethar“ Doležal.",
    license: "Svobodný software pod licencí GNU GPL verze 3 nebo novější. Program je zdarma.",
  },  pl: {
    menu: "O programie",
    menuTitle: "Wersja, autor i licencja",
    title: "O programie",
    version: (v) => `wersja ${v}`,
    about: "Program do drzew genealogicznych. Autor: Martin „Nethar” Doležal.",
    license: "Wolne oprogramowanie na licencji GNU GPL w wersji 3 lub nowszej. Program jest bezpłatny.",
  },
  pt: {
    menu: "Acerca do programa",
    menuTitle: "Versão, autor e licença",
    title: "Acerca do programa",
    version: (v) => `versão ${v}`,
    about: "Programa de árvores genealógicas. Autor: Martin «Nethar» Doležal.",
    license: "Software livre sob a licença GNU GPL versão 3 ou posterior. O programa é gratuito.",
  },

});

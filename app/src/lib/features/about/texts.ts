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
  },
  sk: {
    menu: "O programe",
    menuTitle: "Verzia, autor a licencia",
    title: "O programe",
    version: (v: string) => `verzia ${v}`,
    about: "Program na rodokmene. Autor: Martin „Nethar“ Doležal.",
    license: "Slobodný softvér pod licenciou GNU GPL verzie 3 alebo novšej. Program je zadarmo.",
  },
  en: {
    menu: "About",
    menuTitle: "Version, author and licence",
    title: "About Ancestry",
    version: (v: string) => `version ${v}`,
    about: "Family tree software by Martin “Nethar” Doležal.",
    license: "Free software under the GNU GPL, version 3 or later. The program is free of charge.",
  },
  de: {
    menu: "Über das Programm",
    menuTitle: "Version, Autor und Lizenz",
    title: "Über das Programm",
    version: (v) => `Version ${v}`,
    about: "Programm für Stammbäume. Autor: Martin „Nethar“ Doležal.",
    license: "Freie Software unter der GNU GPL Version 3 oder neuer. Das Programm ist kostenlos.",
  },
  fr: {
    menu: "À propos",
    menuTitle: "Version, auteur et licence",
    title: "À propos d’Ancestry",
    version: (v) => `version ${v}`,
    about: "Logiciel de généalogie. Auteur : Martin « Nethar » Doležal.",
    license: "Logiciel libre sous licence GNU GPL version 3 ou ultérieure. Le programme est gratuit.",
  },
  pl: {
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

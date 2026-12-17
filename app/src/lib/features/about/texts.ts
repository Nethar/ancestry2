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
});

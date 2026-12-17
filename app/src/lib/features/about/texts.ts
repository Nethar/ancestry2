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
});

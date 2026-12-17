// Texty importu GEDCOM.
import { localized } from "$lib/i18n";

export const tx = localized({
  cs: {
    menu: "GEDCOM…",
    menuTitle: "Načíst rodokmen z jiného programu (GEDCOM 5.5, 5.5.1, 7.0, GEDZIP)",
    title: "Import GEDCOM",
    allFiles: "Všechny soubory",
    loaded: (people: number, warnings: number) =>
      `Načteno ${people} osob. ${warnings ? `Upozornění: ${warnings} (v O rodokmenu). ` : ""}Uložte rodokmen tlačítkem Uložit.`,
    intro:
      "Načte rodokmen z jiného programu ve formátu GEDCOM (verze 5.5, 5.5.1 i 7.0, také balíček GEDZIP s fotkami). Otevře se jako nový rodokmen; původní soubor zůstane beze změny.",
    mediaAsLinks: "fotky a soubory jen jako odkazy na soubory na disku",
    keepIds: "převzít identifikátory osob ze souboru",
    loading: "Načítám…",
    choose: "Vybrat soubor…",
  },
  de: {
    menu: "GEDCOM…",
    menuTitle: "Stammbaum aus einem anderen Programm einlesen (GEDCOM 5.5, 5.5.1, 7.0, GEDZIP)",
    title: "GEDCOM-Import",
    allFiles: "Alle Dateien",
    loaded: (people, warnings) =>
      `${people} Personen eingelesen. ${warnings ? `Hinweise: ${warnings} (unter „Über den Stammbaum“). ` : ""}Speichern Sie den Stammbaum mit „Speichern…“.`,
    intro:
      "Liest einen Stammbaum aus einem anderen Programm im GEDCOM-Format ein (Version 5.5, 5.5.1 und 7.0, auch GEDZIP-Pakete mit Fotos). Er wird als neuer Stammbaum geöffnet; die ursprüngliche Datei bleibt unverändert.",
    mediaAsLinks: "Fotos und Dateien nur als Verweise auf Dateien auf der Festplatte",
    keepIds: "Kennungen der Personen aus der Datei übernehmen",
    loading: "Wird eingelesen…",
    choose: "Datei wählen…",
  },
  fr: {
    menu: "GEDCOM…",
    menuTitle: "Importer un arbre d’un autre logiciel (GEDCOM 5.5, 5.5.1, 7.0, GEDZIP)",
    title: "Import GEDCOM",
    allFiles: "Tous les fichiers",
    loaded: (people, warnings) =>
      `${people} personnes importées. ${warnings ? `Avertissements : ${warnings} (dans « À propos de l’arbre »). ` : ""}Enregistrez l’arbre avec « Enregistrer… ».`,
    intro:
      "Importe un arbre d’un autre logiciel au format GEDCOM (versions 5.5, 5.5.1 et 7.0, ainsi que les paquets GEDZIP avec photos). Il s’ouvre comme un nouvel arbre ; le fichier d’origine reste inchangé.",
    mediaAsLinks: "photos et fichiers seulement comme liens vers les fichiers du disque",
    keepIds: "reprendre les numéros des personnes du fichier",
    loading: "Importation…",
    choose: "Choisir un fichier…",
  },
});

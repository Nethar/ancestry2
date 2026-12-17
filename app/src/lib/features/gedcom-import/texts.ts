// Texty importu GEDCOM.
import { localized, pluralPl } from "$lib/i18n";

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
  pl: {
    menu: "GEDCOM…",
    menuTitle: "Wczytaj drzewo z innego programu (GEDCOM 5.5, 5.5.1, 7.0, GEDZIP)",
    title: "Import GEDCOM",
    allFiles: "Wszystkie pliki",
    loaded: (people, warnings) =>
      `Wczytano ${people} ${pluralPl(people, "osobę", "osoby", "osób")}. ${warnings ? `Uwagi: ${warnings} (w „O drzewie”). ` : ""}Zapisz drzewo przyciskiem Zapisz.`,
    intro:
      "Wczytuje drzewo z innego programu w formacie GEDCOM (wersje 5.5, 5.5.1 i 7.0, także pakiet GEDZIP ze zdjęciami). Otworzy się jako nowe drzewo; oryginalny plik pozostanie bez zmian.",
    mediaAsLinks: "zdjęcia i pliki tylko jako odnośniki do plików na dysku",
    keepIds: "przejmij identyfikatory osób z pliku",
    loading: "Wczytywanie…",
    choose: "Wybierz plik…",
  },
  pt: {
    menu: "GEDCOM…",
    menuTitle: "Abrir uma árvore de outro programa (GEDCOM 5.5, 5.5.1, 7.0, GEDZIP)",
    title: "Importar GEDCOM",
    allFiles: "Todos os ficheiros",
    loaded: (people, warnings) =>
      `${people} ${people === 1 ? "pessoa importada" : "pessoas importadas"}. ${warnings ? `Avisos: ${warnings} (em «Sobre a árvore»). ` : ""}Guarde a árvore com o botão Guardar.`,
    intro:
      "Importa uma árvore de outro programa no formato GEDCOM (versões 5.5, 5.5.1 e 7.0, também o pacote GEDZIP com fotografias). Abre-se como nova árvore; o ficheiro original fica inalterado.",
    mediaAsLinks: "fotografias e ficheiros só como ligações a ficheiros no disco",
    keepIds: "manter os identificadores das pessoas do ficheiro",
    loading: "A importar…",
    choose: "Escolher ficheiro…",
  },
});

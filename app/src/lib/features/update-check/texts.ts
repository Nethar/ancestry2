// Texty ruční kontroly aktualizací.
import { localized } from "$lib/i18n";

export const tx = localized({
  cs: {
    menu: "Zkontrolovat aktualizace…",
    menuTitle: "Zjistit, zda je k dispozici nová verze",
    title: "Aktualizace",
    installed: (v: string) => `Nainstalovaná verze: ${v}`,
    checking: "Zjišťuji, zda je k dispozici nová verze…",
    latest: "Máte nejnovější verzi.",
    /** Následuje číslo verze tučně. */
    available: "K dispozici je nová verze",
    installHint: "Program si ji stáhne, nainstaluje a znovu se spustí. Otevřený rodokmen zůstane uložený.",
    failed: "Novou verzi se nepodařilo zjistit. Zkontrolujte připojení k internetu a zkuste to znovu.",
    later: "Později",
    update: "Aktualizovat",
  },
  de: {
    menu: "Nach Updates suchen…",
    menuTitle: "Prüfen, ob eine neue Version verfügbar ist",
    title: "Aktualisierung",
    installed: (v) => `Installierte Version: ${v}`,
    checking: "Es wird geprüft, ob eine neue Version verfügbar ist…",
    latest: "Sie haben die neueste Version.",
    available: "Eine neue Version ist verfügbar:",
    installHint: "Das Programm lädt sie herunter, installiert sie und startet neu. Der geöffnete Stammbaum bleibt gespeichert.",
    failed: "Die neue Version konnte nicht ermittelt werden. Prüfen Sie die Internetverbindung und versuchen Sie es erneut.",
    later: "Später",
    update: "Aktualisieren",
  },
  fr: {
    menu: "Rechercher des mises à jour…",
    menuTitle: "Vérifier si une nouvelle version est disponible",
    title: "Mise à jour",
    installed: (v) => `Version installée : ${v}`,
    checking: "Recherche d’une nouvelle version…",
    latest: "Vous avez la version la plus récente.",
    available: "Une nouvelle version est disponible :",
    installHint: "Le programme la télécharge, l’installe et redémarre. L’arbre ouvert reste enregistré.",
    failed: "Impossible de vérifier la présence d’une nouvelle version. Vérifiez la connexion Internet et réessayez.",
    later: "Plus tard",
    update: "Mettre à jour",
  },
});

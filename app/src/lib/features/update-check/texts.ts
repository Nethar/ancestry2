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
  sk: {
    menu: "Skontrolovať aktualizácie…",
    menuTitle: "Zistiť, či je k dispozícii nová verzia",
    title: "Aktualizácie",
    installed: (v) => `Nainštalovaná verzia: ${v}`,
    checking: "Zisťujem, či je k dispozícii nová verzia…",
    latest: "Máte najnovšiu verziu.",
    available: "K dispozícii je nová verzia",
    installHint: "Program si ju stiahne, nainštaluje a znova sa spustí. Otvorený rodokmeň zostane uložený.",
    failed: "Novú verziu sa nepodarilo zistiť. Skontrolujte pripojenie na internet a skúste to znova.",
    later: "Neskôr",
    update: "Aktualizovať",
  },
  en: {
    menu: "Check for updates…",
    menuTitle: "Find out whether a new version is available",
    title: "Updates",
    installed: (v) => `Installed version: ${v}`,
    checking: "Checking for a new version…",
    latest: "You have the latest version.",
    available: "A new version is available:",
    installHint: "The program will download and install it, then restart. Your open family tree stays saved.",
    failed: "Could not check for a new version. Check your internet connection and try again.",
    later: "Later",
    update: "Update",
  },
});

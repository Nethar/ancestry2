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
});

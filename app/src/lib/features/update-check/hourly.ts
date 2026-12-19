// Kontrola nové verze jednou za hodinu během práce (po spuštění se kontroluje v hlavním okně).
// Ptá se na latest-hourly.json místo latest.json, aby statistiky stahování dál počítaly
// spuštění programu (viz features/updates.rs v src-tauri).
import type { Update } from "@tauri-apps/plugin-updater";
import { checkUpdate } from "./offers";

export const HOURLY_CHECK_MS = 60 * 60 * 1000;

/**
 * Každou hodinu zjistí, jestli nevyšla nová verze, a nalezenou předá `onFound`
 * (hlavní okno pak ukáže stejné tlačítko „Aktualizovat“ jako po spuštění).
 * `known` vrací už nalezenou aktualizaci, aby se po ní dál nekontrolovalo.
 * Bez připojení tiše selže a zkusí to za hodinu. Vrací funkci, která kontrolu zastaví.
 */
export function startHourlyCheck(
  known: () => Update | null,
  onFound: (u: Update) => void,
): () => void {
  const timer = setInterval(() => {
    if (known()) return;
    checkUpdate(true)
      .then((u) => {
        if (u && !known()) onFound(u);
      })
      .catch(() => null);
  }, HOURLY_CHECK_MS);
  return () => clearInterval(timer);
}

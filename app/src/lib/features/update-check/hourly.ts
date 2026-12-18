// Kontrola nové verze jednou za hodinu během práce (po spuštění se kontroluje v hlavním okně).
// Ptá se na latest-hourly.json místo latest.json, aby statistiky stahování dál počítaly
// spuštění programu (viz features/updates.rs v src-tauri).
import { invoke } from "@tauri-apps/api/core";
import { Update } from "@tauri-apps/plugin-updater";

export const HOURLY_CHECK_MS = 60 * 60 * 1000;

type UpdateMetadata = ConstructorParameters<typeof Update>[0];

/**
 * Každou hodinu zjistí, jestli nevyšla nová verze, a nalezenou předá `onFound`
 * (hlavní okno pak ukáže stejné tlačítko „Aktualizovat“ jako po spuštění).
 * `known` vrací už nalezenou aktualizaci, aby se po ní dál nekontrolovalo.
 * Bez připojení tiše selže a zkusí to za hodinu. Vrací funkci, která kontrolu zastaví.
 */
export function startHourlyCheck(known: () => Update | null, onFound: (u: Update) => void): () => void {
  const timer = setInterval(() => {
    if (known()) return;
    invoke<UpdateMetadata | null>("update_check_hourly")
      .then((m) => {
        if (m && !known()) onFound(new Update(m));
      })
      .catch(() => null);
  }, HOURLY_CHECK_MS);
  return () => clearInterval(timer);
}

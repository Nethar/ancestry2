// Dočasný převod nastavení po změně identifikátoru programu (cz.nethar.ancestry →
// cz.nethar.atavia): verze se starým identifikátorem uložila localStorage do souboru,
// tady se načte (jen jednou) a okno se znovu načte už s ním.
// Až všichni uživatelé přejdou na novou verzi, tento soubor se smaže.
import { invoke } from "@tauri-apps/api/core";

if (typeof window !== "undefined" && "__TAURI_INTERNALS__" in window) {
  invoke<string | null>("rename_bridge_take")
    .then((text) => {
      if (!text) return;
      const saved = JSON.parse(text) as Record<string, string>;
      for (const [key, value] of Object.entries(saved)) {
        localStorage.setItem(key.replace(/^ancestry\./, "atavia."), value);
      }
      location.reload();
    })
    .catch(() => {});
}

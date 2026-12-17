// Otevírání rodokmenů z průzkumníka (dvojklik na soubor, „Otevřít v programu“)
// a z druhého spuštění programu, které soubor předá již otevřenému oknu.
import { invoke } from "@tauri-apps/api/core";
import OpenFiles from "./OpenFiles.svelte";

export const background = OpenFiles;

/** Čeká soubor na otevření? (Pak se při startu neotevírá naposledy otevřený rodokmen.) */
export function hasFilesToOpen(): Promise<boolean> {
  return invoke<boolean>("has_open_files").catch(() => false);
}

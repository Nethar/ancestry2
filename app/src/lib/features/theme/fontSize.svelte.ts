// Velikost písma: přiblížení celého okna (Normální 100 %, Větší 115 %, Největší 130 %).
// Je nezávislá na motivu. Přibližuje se celé okno programu (webview), takže se rozložení
// přizpůsobí jako v menším okně; strom si nechává vlastní lupu. Pamatuje se na počítači.
import { getCurrentWebview } from "@tauri-apps/api/webview";

export const FONT_LEVELS = [1, 1.15, 1.3] as const;
export type FontLevel = 0 | 1 | 2;

const STORAGE_KEY = "atavia.fontsize";

/** Zvolená úroveň (reaktivní, aby se podle ní dala zašednout položka nabídky). */
export const font = $state<{ level: FontLevel }>({ level: savedFontLevel() });

/** Uložená úroveň (0 = Normální, když žádná není). */
export function savedFontLevel(): FontLevel {
  try {
    const v = Number(localStorage.getItem(STORAGE_KEY));
    return v === 1 || v === 2 ? v : 0;
  } catch {
    return 0;
  }
}

/** Použije úroveň na okno (bez uložení, např. jako náhled v Nastavení). */
export function applyFontLevel(level: FontLevel) {
  font.level = level;
  if (!("__TAURI_INTERNALS__" in window)) return;
  getCurrentWebview()
    .setZoom(FONT_LEVELS[level])
    .catch((e) => console.error("Velikost písma", e));
}

/** Uloží úroveň a použije ji. */
export function saveFontLevel(level: FontLevel) {
  try {
    if (level === 0) localStorage.removeItem(STORAGE_KEY);
    else localStorage.setItem(STORAGE_KEY, String(level));
  } catch {
    // bez úložiště platí velikost jen do zavření programu
  }
  applyFontLevel(level);
}

/** Zkratky a nabídka: o stupeň větší, menší nebo normální; hned se uloží. */
export function stepFont(dir: "in" | "out" | "reset") {
  const next = dir === "reset" ? 0 : Math.max(0, Math.min(2, font.level + (dir === "in" ? 1 : -1)));
  saveFontLevel(next as FontLevel);
}

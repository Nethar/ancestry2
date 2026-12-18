// Motiv vzhledu programu: uložený výběr a jeho použití na okno.
// Barvy motivů jsou v $lib/theme.css; motiv se zapne atributem data-theme na <html>.
// Stejný klíč čte i app.html, aby okno mělo správné pozadí hned od prvního vykreslení.
import "@fontsource-variable/source-serif-4";

export const THEMES = ["default", "kronika", "citelny"] as const;
export type Theme = (typeof THEMES)[number];

const STORAGE_KEY = "ancestry.theme";

function isTheme(v: unknown): v is Theme {
  return typeof v === "string" && (THEMES as readonly string[]).includes(v);
}

/** Uložený motiv (výchozí, když žádný není nebo je neznámý). */
export function savedTheme(): Theme {
  try {
    const v = localStorage.getItem(STORAGE_KEY);
    return isTheme(v) ? v : "default";
  } catch {
    return "default";
  }
}

/** Použije motiv na okno (bez uložení, např. jako náhled v Nastavení). */
export function applyTheme(theme: Theme) {
  const root = document.documentElement;
  if (theme === "default") delete root.dataset.theme;
  else root.dataset.theme = theme;
}

/** Uloží motiv a použije ho. */
export function saveTheme(theme: Theme) {
  try {
    if (theme === "default") localStorage.removeItem(STORAGE_KEY);
    else localStorage.setItem(STORAGE_KEY, theme);
  } catch {
    // bez úložiště platí motiv jen do zavření programu
  }
  applyTheme(theme);
}

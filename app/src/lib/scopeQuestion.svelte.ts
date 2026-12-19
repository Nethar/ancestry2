// Otázka „komu se úprava týká“: změna rodičů jen jedné osobě, nebo i sourozencům,
// partner i jako rodič dětí … Program se ptá jen tehdy, když by úprava změnila
// i někoho dalšího. Okno (ScopeChoice.svelte; soubor se jmenuje jinak kvůli Windows, kde velikost písmen nerozlišuje) je v hlavním okně jen jednou.

export interface ScopeOption {
  label: string;
  /** Hlavní (doporučená) volba je zvýrazněná. */
  primary?: boolean;
}

export interface ScopeQuestion {
  title: string;
  text: string;
  options: ScopeOption[];
}

export const scopeChoice = $state<{ open: (ScopeQuestion & { resolve: (i: number | null) => void }) | null }>({ open: null });

/** Zeptá se a vrátí pořadí zvolené možnosti, nebo null (Zrušit, Esc). */
export function chooseScope(q: ScopeQuestion): Promise<number | null> {
  scopeChoice.open?.resolve(null);
  return new Promise((resolve) => {
    scopeChoice.open = { ...q, resolve };
  });
}

/** Jména osob do otázky: „Helena, Kateřina“. */
export const names = (people: { name: string }[]) => people.map((p) => p.name).join(", ");

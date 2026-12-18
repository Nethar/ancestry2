// Položky horní lišty s nabídkami (Soubor, Rodokmen, Přehledy, Nápověda).

/** Položka nabídky: příkaz, podnabídka, nebo oddělovač. */
export type MenuEntry =
  | { separator: true }
  | {
      separator?: false;
      label: string;
      /** Bublinová nápověda. */
      title?: string;
      /** Doplňující text za názvem položky (šedě, např. složka rodokmenu). */
      detail?: string;
      /** Klávesová zkratka zobrazená vpravo (jen popis, obsluhuje ji hlavní okno). */
      shortcut?: string;
      /** Zkratka pro systémovou lištu na Macu (zápis Tauri, např. „CmdOrCtrl+N“). */
      accel?: string;
      /** Vestavěný příkaz (undo, redo, settings …), podle něj ho systémová lišta zařadí jinam. */
      id?: string;
      disabled?: boolean;
      /** Číslo u položky (např. počet upozornění). */
      badge?: number;
      /** Id funkce z registru (pro testy). */
      feature?: string;
      action?: () => void;
      submenu?: MenuEntry[];
    };

/** Nabídka v liště. */
export interface TopMenu {
  id: string;
  label: string;
  badge?: number;
  items: MenuEntry[];
}

/** Odstraní oddělovače na začátku, na konci a zdvojené. */
export function tidy(items: MenuEntry[]): MenuEntry[] {
  const out: MenuEntry[] = [];
  for (const i of items) {
    if (i.separator && (!out.length || out[out.length - 1].separator)) continue;
    out.push(i);
  }
  while (out.length && out[out.length - 1].separator) out.pop();
  return out;
}

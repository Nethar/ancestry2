// Typy pro export webu a tabulky (odpovídají ancestry_core::web).

/** Výběr osob podle skupin. */
export interface Selection {
  groups_only: string[];
  groups_hide: string[];
}

export const emptySelection = (): Selection => ({ groups_only: [], groups_hide: [] });

/** Načte uložené nastavení exportu (pamatuje se mezi spuštěními). */
export function loadSettings<T>(key: string, fallback: T): T {
  try {
    const raw = localStorage.getItem(key);
    return raw ? { ...fallback, ...JSON.parse(raw) } : fallback;
  } catch {
    return fallback;
  }
}

export function saveSettings(key: string, value: unknown) {
  try {
    localStorage.setItem(key, JSON.stringify(value));
  } catch {
    /* nastavení se jen nezapamatuje */
  }
}

/** Název souboru bez znaků, které systémy nepovolují. */
export function safeFileName(name: string, fallback = "Rodokmen"): string {
  return (name.trim() || fallback).replace(/[\\/:*?"<>|]/g, "_");
}

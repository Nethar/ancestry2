// Nabídka akcí s osobou na pravém tlačítku. Je všude stejná: v seznamu osob, u příbuzných
// na kartě, ve výsledcích hledání … Hlavní okno ji vykreslí (+page.svelte) a akce, které
// patří kartě osoby (přidat příbuzného, smazat), jí předá přes `cardRequest`.

/** Akce, kterou provede karta osoby, až se osoba ukáže. */
export type CardAction = "parent" | "partner" | "child" | "delete" | "edit";

export const personMenu = $state<{
  /** Otevřená nabídka: kde a pro koho. */
  open: { x: number; y: number; id: number } | null;
  /** Akce čekající na kartu osoby. */
  request: { id: number; action: CardAction } | null;
}>({ open: null, request: null });

/** Obsluha pravého tlačítka na osobě. */
export function openPersonMenu(e: MouseEvent, id: number) {
  e.preventDefault();
  e.stopPropagation();
  personMenu.open = { x: e.clientX, y: e.clientY, id };
}

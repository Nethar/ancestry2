// Filtr seznamu osob (skupina nebo nepřipojené osoby). Sdílí ho seznam v hlavním okně
// a formulář osoby: nová osoba se nabídne do skupiny, která je právě ve filtru („aktivní skupina“).
export type ListFilter = number | "unconnected" | null;

export const listFilter = $state({
  /** Číslo skupiny, „unconnected“, nebo null pro všechny osoby. */
  value: null as ListFilter,
  /** Osoby, které filtru vyhovují (null = bez filtru). */
  ids: null as Set<number> | null,
});

/** Aktivní skupina pro novou osobu. */
export function activeGroup(): number | null {
  return typeof listFilter.value === "number" ? listFilter.value : null;
}

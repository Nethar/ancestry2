// Pomůcky pro množná čísla.

/** Česká a slovenská množná čísla: 1 osoba, 2–4 osoby, 5 osob. */
export function pluralCs(n: number, one: string, few: string, many: string): string {
  const a = Math.abs(n);
  return a === 1 ? one : a >= 2 && a <= 4 ? few : many;
}

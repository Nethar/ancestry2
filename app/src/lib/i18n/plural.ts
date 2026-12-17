// Pomůcky pro množná čísla.

/** Česká a slovenská množná čísla: 1 osoba, 2–4 osoby, 5 osob. */
export function pluralCs(n: number, one: string, few: string, many: string): string {
  const a = Math.abs(n);
  return a === 1 ? one : a >= 2 && a <= 4 ? few : many;
}

/** Polská množná čísla: 1 osoba, 2–4 osoby (i 22–24 …, ale ne 12–14), jinak osób. */
export function pluralPl(n: number, one: string, few: string, many: string): string {
  const a = Math.abs(n);
  if (a === 1) return one;
  const d = a % 10;
  const t = a % 100;
  return d >= 2 && d <= 4 && (t < 12 || t > 14) ? few : many;
}

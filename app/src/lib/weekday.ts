// Den v týdnu u přesného data (jako v Ancestry 1 vedle data narození, úmrtí a svatby).
import { t } from "./i18n";

/** Přesné datum `12.3.1890` (i „odvozeno 12.3.1890 (…)“); u neúplného nebo přibližného null. */
export function exactDate(text: string): { year: number; month: number; day: number } | null {
  const m = /^\s*(?:(?:odvozeno|odvodené|int|interpreted|abgeleitet|wywodzone|retirado|interprété|interpretado)\s+)?(\d{1,2})\s*\.\s*(\d{1,2})\s*\.\s*(\d{1,4})\s*(?:\(.*\))?\s*$/i.exec(text);
  if (!m) return null;
  const [day, month, year] = [Number(m[1]), Number(m[2]), Number(m[3])];
  if (month < 1 || month > 12 || day < 1 || year < 1) return null;
  const d = new Date(2000, month - 1, day);
  d.setFullYear(year);
  if (d.getMonth() !== month - 1 || d.getDate() !== day) return null;
  return { year, month, day };
}

/** Název dne v týdnu („středa“), nebo null, když datum není přesné. */
export function weekdayOf(text: string): string | null {
  const d = exactDate(text);
  if (!d) return null;
  const js = new Date(2000, d.month - 1, d.day);
  js.setFullYear(d.year);
  return t().dates.weekdays[(js.getDay() + 6) % 7] ?? null;
}

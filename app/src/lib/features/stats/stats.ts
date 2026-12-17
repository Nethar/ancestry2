// Typy statistiky rodokmenu a četností jmen (ancestry_core::calendar::stats, names).
import { MONTHS, WEEKDAYS, type Block } from "../anniversaries/calendar";

export interface StatPerson {
  id: number;
  name: string;
}
export interface PersonAge {
  person: StatPerson;
  age: string;
  years: number;
}
export interface GroupStats {
  label: string;
  count: number;
  living: number;
  oldest_deceased: PersonAge | null;
  youngest_deceased: PersonAge | null;
  oldest_living: PersonAge | null;
  youngest_living: PersonAge | null;
  avg_lifespan: number | null;
  lifespan_count: number;
  avg_first_marriage: number | null;
  first_marriage_count: number;
  avg_first_child: number | null;
  first_child_count: number;
  common_names: string[];
  common_name_count: number;
}
export interface Record {
  label: string;
  value: string;
  persons: StatPerson[];
}
export interface TreeStatistics {
  people: number;
  living: number;
  men: number;
  men_living: number;
  women: number;
  women_living: number;
  unknown_sex: number;
  families: number;
  marriages: number;
  divorces: number;
  generations: number;
  places: number;
  earliest_birth: PersonAge | null;
  latest_birth: PersonAge | null;
  groups: GroupStats[];
  records: Record[];
  months: [number, number, number][];
  weekdays: [number, number, number][];
  centuries: { label: string; births: number; avg_lifespan: number | null }[];
  trivia: string[];
  ignored_old_living: number;
}

export type NameField = "given" | "surname" | "birth_surname";
export type SexFilter = "all" | "male" | "female";
export interface NameCount {
  name: string;
  count: number;
  men: number;
  women: number;
  percent: number;
}
export interface NameFrequencies {
  rows: NameCount[];
  total: number;
  distinct: number;
}

export const FIELD_LABELS: Record2<NameField> = {
  given: "Křestní jména",
  surname: "Příjmení",
  birth_surname: "Rodná příjmení",
};
export const SEX_LABELS: Record2<SexFilter> = { all: "všichni", male: "muži", female: "ženy" };
type Record2<K extends string> = { [k in K]: string };

/** „64 let“ (zaokrouhleno), nebo pomlčka. */
export function years(y: number | null): string {
  if (y === null) return "–";
  const n = Math.round(y);
  return `${n} ${n === 1 ? "rok" : n >= 2 && n <= 4 ? "roky" : "let"}`;
}

export function ageText(a: PersonAge | null): string {
  return a ? `${a.person.name} (${a.age})` : "–";
}

export function percent(p: number): string {
  return `${p.toLocaleString("cs", { maximumFractionDigits: 1 })} %`;
}

const COLS = ["Narození", "Úmrtí", "Svatby"];

/** Statistika jako dokument do PDF (i jako prostý text). */
export function statsBlocks(s: TreeStatistics): Block[] {
  const blocks: Block[] = [];
  blocks.push({ type: "heading", text: "Počty" });
  blocks.push({
    type: "table",
    columns: [{ title: "", width: 3 }, { title: "Celkem", width: 1, right: true }, { title: "Žijících", width: 1, right: true }],
    rows: [
      ["Osoby", `${s.people}`, `${s.living}`],
      ["Muži", `${s.men}`, `${s.men_living}`],
      ["Ženy", `${s.women}`, `${s.women_living}`],
      ...(s.unknown_sex ? [["Neznámé pohlaví", `${s.unknown_sex}`, ""]] : []),
      ["Rodiny (svazky)", `${s.families}`, ""],
      ["Sňatky", `${s.marriages}`, ""],
      ["Rozvody", `${s.divorces}`, ""],
      ["Generace (nejdelší řada)", `${s.generations}`, ""],
      ["Místa", `${s.places}`, ""],
    ],
  });
  blocks.push({ type: "heading", text: "Věk" });
  const g = s.groups;
  const row = (label: string, f: (x: GroupStats) => string) => [label, ...g.map(f)];
  blocks.push({
    type: "table",
    columns: [{ title: "", width: 2 }, ...g.map((x) => ({ title: x.label, width: 2 }))],
    rows: [
      row("Nejvyšší věk ze zesnulých", (x) => ageText(x.oldest_deceased)),
      row("Nejnižší věk ze zesnulých", (x) => ageText(x.youngest_deceased)),
      row("Nejstarší žijící", (x) => ageText(x.oldest_living)),
      row("Nejmladší žijící", (x) => ageText(x.youngest_living)),
      row("Průměrná délka života", (x) => years(x.avg_lifespan)),
      row("Průměrný věk při 1. sňatku", (x) => years(x.avg_first_marriage)),
      row("Průměrný věk při 1. dítěti", (x) => years(x.avg_first_child)),
      row("Nejčastější jméno", (x) => (x.common_names.length ? `${x.common_names.join(", ")} (${x.common_name_count}×)` : "–")),
    ],
  });
  if (s.records.length) {
    blocks.push({ type: "heading", text: "Rekordy" });
    blocks.push({
      type: "table",
      columns: [{ title: "", width: 2 }, { title: "", width: 2 }, { title: "", width: 3 }],
      rows: s.records.map((r) => [r.label, r.value, r.persons.map((p) => p.name).join("; ")]),
    });
  }
  if (s.trivia.length) {
    blocks.push({ type: "heading", text: "Zajímavosti" });
    for (const t of s.trivia) blocks.push({ type: "text", text: t });
  }
  blocks.push({ type: "heading", text: "Měsíce" });
  blocks.push({
    type: "table",
    columns: [{ title: "Měsíc", width: 2 }, ...COLS.map((c) => ({ title: c, width: 1, right: true }))],
    rows: s.months.map((r, i) => [MONTHS[i], ...r.map(String)]),
  });
  blocks.push({ type: "heading", text: "Dny v týdnu" });
  blocks.push({
    type: "table",
    columns: [{ title: "Den", width: 2 }, ...COLS.map((c) => ({ title: c, width: 1, right: true }))],
    rows: s.weekdays.map((r, i) => [WEEKDAYS[i], ...r.map(String)]),
  });
  if (s.centuries.length) {
    blocks.push({ type: "heading", text: "Po stoletích" });
    blocks.push({
      type: "table",
      columns: [{ title: "Století narození", width: 2 }, { title: "Narozených", width: 1, right: true }, { title: "Průměrná délka života", width: 1.5, right: true }],
      rows: s.centuries.map((c) => [c.label, `${c.births}`, years(c.avg_lifespan)]),
    });
  }
  blocks.push({
    type: "note",
    text: "Statistiky počítají jen s osobami, které mají potřebné údaje vyplněné. Data s neznámým dnem se počítají přibližně.",
  });
  return blocks;
}

/** Dokument jako prostý text (pro „Uložit jako text“). */
export function blocksToText(title: string, blocks: Block[]): string {
  const out = [title, ""];
  for (const b of blocks) {
    if (b.type === "heading") out.push("", b.text.toUpperCase());
    else if (b.type === "text" || b.type === "note") out.push(b.text);
    else if (b.type === "table") {
      const widths = b.columns.map((c, i) => Math.max(c.title.length, ...b.rows.map((r) => (r[i] ?? "").length)));
      const line = (cells: string[]) =>
        cells.map((c, i) => (b.columns[i]?.right ? c.padStart(widths[i]) : c.padEnd(widths[i]))).join("  ").trimEnd();
      if (b.columns.some((c) => c.title)) out.push(line(b.columns.map((c) => c.title)));
      for (const r of b.rows) out.push(line(r));
    } else if (b.type === "bars") {
      for (const bar of b.bars) out.push(`${bar.label}\t${bar.text}`);
    }
  }
  return out.join("\n") + "\n";
}

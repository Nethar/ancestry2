// Typy a pomůcky bloku výročí, statistiky, seznamu osob a kalkulačky dat
// (odpovídají modulu ancestry_core::calendar).
import { invoke } from "@tauri-apps/api/core";
import { save } from "@tauri-apps/plugin-dialog";
import type { AppApi } from "../types";

export interface Ymd {
  year: number;
  month: number;
  day: number;
}

export type AnniversaryKind = "birth" | "death" | "wedding";

export interface Anniversary {
  kind: AnniversaryKind;
  month: number;
  day: number | null;
  year: number;
  years: number;
  persons: { id: number; name: string }[];
  living: boolean;
  divorced: boolean;
  approximate: boolean;
  round: boolean;
  date: string;
  label: string;
  days_until: number | null;
  on: Ymd | null;
}

export interface AnniversaryFilter {
  births_living: boolean;
  births_deceased: boolean;
  deaths: boolean;
  weddings_living: boolean;
  weddings_deceased: boolean;
  divorced: boolean;
  approximate: boolean;
}

export const FILTER_LABELS: [keyof AnniversaryFilter, string][] = [
  ["births_living", "narozeniny žijících"],
  ["births_deceased", "výročí narození zesnulých"],
  ["deaths", "výročí úmrtí"],
  ["weddings_living", "výročí svatby žijících"],
  ["weddings_deceased", "výročí svatby zesnulých"],
  ["divorced", "i rozvedená manželství"],
  ["approximate", "i přibližná data (okolo, odhadem)"],
];

export const MONTHS = [
  "leden", "únor", "březen", "duben", "květen", "červen",
  "červenec", "srpen", "září", "říjen", "listopad", "prosinec",
];
export const MONTHS_GENITIVE = [
  "ledna", "února", "března", "dubna", "května", "června",
  "července", "srpna", "září", "října", "listopadu", "prosince",
];
export const WEEKDAYS = ["pondělí", "úterý", "středa", "čtvrtek", "pátek", "sobota", "neděle"];

/** Lidové názvy výročí svatby (jako v Ancestry 1). */
export const WEDDING_NAMES: [number, string][] = [
  [1, "bavlněná"], [2, "papírová"], [3, "kožená"], [4, "květinová"], [5, "dřevěná"],
  [6, "železná"], [7, "vlněná"], [8, "bronzová"], [9, "měděná"], [10, "cínová"],
  [11, "ocelová"], [12, "hedvábná"], [13, "krajková"], [14, "slonovinová"], [15, "křišťálová"],
  [20, "porcelánová"], [25, "stříbrná"], [30, "perlová"], [35, "korálová"], [40, "rubínová"],
  [45, "safírová"], [50, "zlatá"], [55, "smaragdová"], [60, "diamantová"], [65, "kamenná"],
  [70, "platinová"],
];

/** Dnešní datum podle místního času počítače. */
export function today(): Ymd {
  const d = new Date();
  return { year: d.getFullYear(), month: d.getMonth() + 1, day: d.getDate() };
}

export function toIso(d: Ymd): string {
  return `${String(d.year).padStart(4, "0")}-${String(d.month).padStart(2, "0")}-${String(d.day).padStart(2, "0")}`;
}

export function fromIso(s: string): Ymd | null {
  const m = /^(\d{4})-(\d{2})-(\d{2})$/.exec(s);
  return m ? { year: +m[1], month: +m[2], day: +m[3] } : null;
}

export function weekday(d: Ymd): string {
  const js = new Date(d.year, d.month - 1, d.day);
  js.setFullYear(d.year);
  return WEEKDAYS[(js.getDay() + 6) % 7];
}

/** „17. prosince“ */
export function dayMonth(month: number, day: number | null): string {
  return day ? `${day}. ${MONTHS_GENITIVE[month - 1]}` : MONTHS[month - 1];
}

/** „dnes“, „zítra“, „za 3 dny“ */
export function whenText(days: number | null): string {
  if (days === null) return "";
  if (days === 0) return "dnes";
  if (days === 1) return "zítra";
  if (days < 5) return `za ${days} dny`;
  return `za ${days} dní`;
}

// ── Nastavení bloku (pamatuje si aplikace, ne rodokmen) ──

export interface CalendarSettings {
  /** Připomínat výročí po otevření rodokmenu. */
  remind: boolean;
  /** Kolik dní dopředu připomínat. */
  remindDays: number;
  /** Která výročí připomínat. */
  remindFilter: AnniversaryFilter;
  /** Výběr výročí v okně Výročí. */
  filter: AnniversaryFilter;
  /** Výběr výročí pro kalendář (PDF, .ics). */
  calendarFilter: AnniversaryFilter;
}

export const ALL: AnniversaryFilter = {
  births_living: true,
  births_deceased: true,
  deaths: true,
  weddings_living: true,
  weddings_deceased: true,
  divorced: false,
  approximate: true,
};

const DEFAULTS: CalendarSettings = {
  remind: true,
  remindDays: 7,
  // připomínají se hlavně žijící (jako narozeniny a svatby v kalendáři Ancestry 1)
  remindFilter: { ...ALL, births_deceased: false, weddings_deceased: false, deaths: false },
  filter: { ...ALL },
  calendarFilter: { ...ALL, births_deceased: false, deaths: false, weddings_deceased: false },
};

const KEY = "calendarSettings";

export function loadSettings(): CalendarSettings {
  try {
    const s = JSON.parse(localStorage.getItem(KEY) ?? "{}");
    return {
      ...DEFAULTS,
      ...s,
      remindFilter: { ...DEFAULTS.remindFilter, ...s.remindFilter },
      filter: { ...DEFAULTS.filter, ...s.filter },
      calendarFilter: { ...DEFAULTS.calendarFilter, ...s.calendarFilter },
    };
  } catch {
    return structuredClone(DEFAULTS);
  }
}

export function saveSettings(s: CalendarSettings) {
  localStorage.setItem(KEY, JSON.stringify(s));
}

// ── Dokumenty do PDF (ancestry_core::calendar::doc) ──

export interface Column {
  title: string;
  width?: number;
  right?: boolean;
}

export type Block =
  | { type: "heading"; text: string }
  | { type: "text"; text: string }
  | { type: "note"; text: string }
  | { type: "gap" }
  | { type: "table"; columns: Column[]; rows: string[][] }
  | { type: "bars"; bars: { label: string; value: number; text: string }[] }
  | { type: "page_break" };

export interface PdfDocument {
  title: string;
  subtitle?: string;
  landscape?: boolean;
  blocks: Block[];
}

function safeName(s: string): string {
  return s.replace(/[\\/:*?"<>|]+/g, " ").trim() || "Ancestry";
}

/** Uloží dokument jako PDF (zeptá se na soubor). */
export async function savePdf(app: AppApi, doc: PdfDocument, name = doc.title) {
  const path = await save({
    defaultPath: `${safeName(name)}.pdf`,
    filters: [{ name: "PDF", extensions: ["pdf"] }],
  });
  if (!path) return;
  try {
    await invoke("calendar_save_pdf", { doc, path });
    app.notify("PDF je uložené.");
  } catch (e) {
    app.error((e as { message?: string }).message ?? String(e));
  }
}

/** Otevře dokument jako PDF k tisku. */
export async function printPdf(app: AppApi, doc: PdfDocument) {
  try {
    await invoke("calendar_print_pdf", { doc });
  } catch (e) {
    app.error((e as { message?: string }).message ?? String(e));
  }
}

/** Uloží prostý text (např. tabulku pro Excel). */
export async function saveText(app: AppApi, text: string, name: string, ext = "txt") {
  const path = await save({
    defaultPath: `${safeName(name)}.${ext}`,
    filters: [{ name: ext === "tsv" ? "Tabulka (Excel)" : "Text", extensions: [ext] }],
  });
  if (!path) return;
  try {
    await invoke("save_text", { path, text });
    app.notify("Uloženo.");
  } catch (e) {
    app.error((e as { message?: string }).message ?? String(e));
  }
}

export function errorText(e: unknown): string {
  return (e as { message?: string }).message ?? String(e);
}

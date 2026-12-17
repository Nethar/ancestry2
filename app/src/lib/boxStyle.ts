// Vzhled boxů ve stromech a zobrazeních: šablona řádků s údaji osoby
// (jako „vzor řádků“ v Ancestry 1), šířka boxu, portrét barevně, černobíle
// nebo bez a popisek svatby u spojnice partnerů.
import { invoke } from "@tauri-apps/api/core";
import { t } from "./i18n";
import { BOX_H, BOX_W, splitName, years, type Layout } from "./treeLayout";
import type { PersonRef } from "./types";

export interface BoxLine {
  text: string;
  bold?: boolean;
}

export type PhotoMode = "color" | "gray" | "none";

export interface BoxStyle {
  lines: BoxLine[];
  wide: boolean;
  photo: PhotoMode;
  /** Šablona popisku svatby (nejvýš dva řádky); prázdná = bez popisku. */
  wedding: string[];
}

export const DEFAULT_BOX: BoxStyle = {
  lines: [{ text: "{jméno}" }, { text: "{příjmení}", bold: true }, { text: "{roky}" }],
  wide: false,
  photo: "color",
  wedding: [],
};

/** Údaje, které jdou vložit do šablony boxu osoby. */
export const PERSON_TOKENS: { token: string; key: string }[] = [
  { token: "jméno", key: "given" },
  { token: "příjmení", key: "surname" },
  { token: "rodné příjmení", key: "birth_surname" },
  { token: "příjmení po sňatku", key: "married_surname" },
  { token: "přezdívka", key: "nickname" },
  { token: "titul před", key: "title_before" },
  { token: "titul za", key: "title_after" },
  { token: "roky", key: "years" },
  { token: "věk", key: "age" },
  { token: "narození", key: "birth" },
  { token: "místo narození", key: "birth_place" },
  { token: "křest", key: "baptism" },
  { token: "místo křtu", key: "baptism_place" },
  { token: "úmrtí", key: "death" },
  { token: "místo úmrtí", key: "death_place" },
  { token: "příčina úmrtí", key: "death_cause" },
  { token: "pohřeb", key: "burial" },
  { token: "místo pohřbu", key: "burial_place" },
  { token: "povolání", key: "occupation" },
  { token: "všechna povolání", key: "occupation_all" },
  { token: "vzdělání", key: "education" },
  { token: "bydliště", key: "residence" },
  { token: "ID", key: "ident" },
];

export const UNION_TOKENS: { token: string; key: string }[] = [
  { token: "svatba", key: "wedding" },
  { token: "místo svatby", key: "wedding_place" },
  { token: "rozvod", key: "divorce" },
  { token: "místo rozvodu", key: "divorce_place" },
];

/** Hotové šablony k rychlému výběru. */
export const PRESETS: { label: string; style: Partial<BoxStyle> }[] = [
  { get label() { return t().boxStyle.presetNameYears; }, style: { lines: DEFAULT_BOX.lines } },
  {
    get label() { return t().boxStyle.presetDates; },
    style: {
      lines: [
        { text: "{titul před} {jméno} {titul za}" },
        { text: "{příjmení}", bold: true },
        { text: "* {narození} {místo narození}" },
        { text: "† {úmrtí} {místo úmrtí}" },
      ],
      wide: true,
    },
  },
  {
    get label() { return t().boxStyle.presetOccupation; },
    style: {
      lines: [{ text: "{jméno} {příjmení}", bold: true }, { text: "{roky}" }, { text: "{povolání}" }],
    },
  },
  { get label() { return t().boxStyle.presetName; }, style: { lines: [{ text: "{jméno}" }, { text: "{příjmení}", bold: true }] } },
];

export function normalizeStyle(raw: unknown): BoxStyle {
  const s = (raw && typeof raw === "object" ? raw : {}) as Partial<BoxStyle>;
  const lines = Array.isArray(s.lines)
    ? s.lines.filter((l) => l && typeof l.text === "string").map((l) => ({ text: l.text, bold: !!l.bold })).slice(0, 8)
    : DEFAULT_BOX.lines;
  return {
    lines: lines.length ? lines : DEFAULT_BOX.lines,
    wide: !!s.wide,
    photo: s.photo === "gray" || s.photo === "none" ? s.photo : "color",
    wedding: Array.isArray(s.wedding) ? s.wedding.filter((l) => typeof l === "string").slice(0, 2) : [],
  };
}

/** Vzhled boxů záložky Strom (pamatuje si ho okno). */
export function savedTreeStyle(): BoxStyle {
  try {
    return normalizeStyle(JSON.parse(localStorage.getItem("treeBox") ?? "{}"));
  } catch {
    return normalizeStyle({});
  }
}

export function saveTreeStyle(style: BoxStyle) {
  localStorage.setItem("treeBox", JSON.stringify(style));
}

export function boxSize(style: BoxStyle): { boxW: number; boxH: number } {
  return { boxW: style.wide ? 236 : BOX_W, boxH: Math.max(BOX_H, 18 + 16 * style.lines.length) };
}

/** Mezera mezi partnery, aby se vešel popisek svatby. */
export function unionGap(style: BoxStyle, horizontal: boolean): number | undefined {
  if (!style.wedding.some((l) => l.trim())) return undefined;
  return horizontal ? 18 + 14 * style.wedding.filter((l) => l.trim()).length : 120;
}

const TOKEN = /\{([^{}]+)\}/g;

/**
 * Doplní údaje do řádku šablony. Řádek, ve kterém jsou jen prázdné údaje,
 * zůstane prázdný (žádné osamělé „* “).
 */
export function fillLine(template: string, value: (token: string) => string): string {
  let tokens = 0;
  let filled = 0;
  const text = template.replace(TOKEN, (_, t: string) => {
    tokens++;
    const v = value(t.trim());
    if (v) filled++;
    return v;
  });
  if (tokens && !filled) return "";
  return text
    .replace(/\s+/g, " ")
    .replace(/\s+([,)])/g, "$1")
    .replace(/\(\s*\)/g, "")
    .replace(/^[\s,]+|[\s,]+$/g, "");
}

export type Fields = Record<string, string>;

const csKey = new Map([...PERSON_TOKENS, ...UNION_TOKENS].map((t) => [t.token, t.key]));
const csToken = new Map([...PERSON_TOKENS, ...UNION_TOKENS].map((t) => [t.key, t.token]));

/** Název údaje v jazyce programu (šablony se ukládají česky). */
export function tokenName(key: string): string {
  return t().boxTokens[key] ?? csToken.get(key) ?? key;
}

/** Klíč údaje podle jeho názvu česky nebo v jazyce programu. */
function tokenKey(token: string): string | undefined {
  const k = csKey.get(token);
  if (k) return k;
  for (const [key, name] of Object.entries(t().boxTokens)) if (name === token) return key;
  return undefined;
}

function mapTokens(text: string, to: (key: string) => string): string {
  return text.replace(TOKEN, (all, raw: string) => {
    const key = tokenKey(raw.trim());
    return key ? `{${to(key)}}` : all;
  });
}

/** Šablona s názvy údajů v jazyce programu (pro úpravy v okně). */
export function localizeStyle(style: BoxStyle): BoxStyle {
  return { ...style, lines: style.lines.map((l) => ({ ...l, text: mapTokens(l.text, tokenName) })), wedding: style.wedding.map((w) => mapTokens(w, tokenName)) };
}

/** Šablona s českými názvy údajů (tak se ukládá). */
export function canonicalStyle(style: BoxStyle): BoxStyle {
  const cs = (k: string) => csToken.get(k) ?? k;
  return { ...style, lines: style.lines.map((l) => ({ ...l, text: mapTokens(l.text, cs) })), wedding: style.wedding.map((w) => mapTokens(w, cs)) };
}

const personKey = { get: tokenKey };
const unionKey = { get: tokenKey };

/** Hodnota údaje osoby; bez načtených údajů aspoň jméno a roky z odkazu na osobu. */
function personValue(p: PersonRef, f: Fields | undefined, token: string): string {
  const key = personKey.get(token);
  if (!key) return "";
  if (key === "years") return years(p);
  if (f) return f[key] ?? "";
  const [given, surname] = splitName(p.name, false);
  if (key === "given") return given;
  if (key === "surname") return surname;
  if (key === "birth") return p.birth ?? "";
  if (key === "death") return p.death ?? "";
  return "";
}

function cut(s: string, max: number): string {
  return s.length > max ? s.slice(0, Math.max(1, max - 1)) + "…" : s;
}

/** Řádky boxu osoby podle šablony, zkrácené na šířku boxu. */
export function personLines(p: PersonRef, f: Fields | undefined, style: BoxStyle): BoxLine[] {
  const { boxW } = boxSize(style);
  const portrait = style.photo !== "none" && p.portrait !== null;
  const room = boxW - (portrait ? 58 : 14) - 8;
  return style.lines.map((l) => {
    const text = fillLine(l.text, (t) => personValue(p, f, t));
    return { text: cut(text, Math.floor(room / (l.bold ? 7.8 : 6.4))), bold: l.bold };
  });
}

export function unionLines(f: Fields | undefined, style: BoxStyle, maxChars: number): string[] {
  return style.wedding
    .filter((l) => l.trim())
    .map((l) => cut(fillLine(l, (t) => f?.[unionKey.get(t) ?? ""] ?? ""), maxChars));
}

/** Načtené údaje osob a svazků (podle čísla), sdílené mezi vykresleními. */
export interface Details {
  people: Map<number, Fields>;
  unions: Map<number, Fields>;
}

export function emptyDetails(): Details {
  return { people: new Map(), unions: new Map() };
}

/** Dočte údaje, které ještě chybí. Vrací nový objekt, jen když se něco načetlo. */
export async function loadDetails(d: Details, people: number[], unions: number[]): Promise<Details> {
  const needP = [...new Set(people)].filter((id) => !d.people.has(id));
  const needU = [...new Set(unions)].filter((id) => !d.unions.has(id));
  if (!needP.length && !needU.length) return d;
  const [ps, us] = await Promise.all([
    needP.length ? invoke<{ id: number; fields: Fields }[]>("box_details", { ids: needP }) : [],
    needU.length ? invoke<{ id: number; fields: Fields }[]>("union_details", { ids: needU }) : [],
  ]);
  const next: Details = { people: new Map(d.people), unions: new Map(d.unions) };
  for (const p of ps) next.people.set(p.id, p.fields);
  for (const id of needP) if (!next.people.has(id)) next.people.set(id, {});
  for (const u of us) next.unions.set(u.id, u.fields);
  for (const id of needU) if (!next.unions.has(id)) next.unions.set(id, {});
  return next;
}

/** Potřebuje šablona údaje z rodokmenu (víc než jméno a roky)? */
export function needsDetails(style: BoxStyle): boolean {
  return style.lines.some((l) => [...l.text.matchAll(TOKEN)].some((m) => !["roky"].includes(m[1].trim())));
}

/** Doplní do rozvržení řádky boxů, popisky svateb a způsob zobrazení portrétů. */
export function decorate(layout: Layout, style: BoxStyle, d: Details): Layout {
  const horizontal = layout.orientation === "horizontal";
  const maxChars = horizontal ? 30 : 18;
  return {
    ...layout,
    photo: style.photo,
    nodes: layout.nodes.map((n) => ({ ...n, lines: personLines(n.person, d.people.get(n.person.id), style) })),
    edges: layout.edges.map((e) =>
      e.union && e.family !== undefined && e.mid ? { ...e, label: unionLines(d.unions.get(e.family), style, maxChars).filter((l) => l) } : e,
    ),
  };
}

/** Počet bodů na řádek popisku svatby (pro rozvržení na obrazovce i v SVG). */
export const LABEL_LINE = 13;

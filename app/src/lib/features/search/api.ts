// Typy a popisky pro hledání, skupiny, hromadné operace a kontrolu rodokmenu
// (příkazy v src-tauri/src/features/search.rs).
import type { PersonRef } from "$lib/types";

export type TextField =
  | "given" | "surname" | "birth_surname" | "titles" | "ident"
  | "birth_place" | "baptism_place" | "godparents" | "death_place" | "burial_place" | "death_cause"
  | "marriage_place" | "officiant" | "witnesses"
  | "residence" | "education" | "occupation"
  | "religion" | "nationality" | "citizenship" | "contacts" | "custom" | "notes" | "registry";

export type DateField = "birth" | "baptism" | "death" | "burial" | "marriage" | "divorce";
export type DateMode = "exact" | "between" | "after" | "before";

export interface HitMatch {
  field: string;
  value: string;
}
export interface SearchHit {
  person: PersonRef;
  matches: HitMatch[];
}
export interface SearchResult {
  hits: SearchHit[];
  total: number;
}

/** Pole pro hledání slov po skupinách (jako ve formuláři Ancestry 1). */
export const TEXT_FIELDS: { title: string; fields: [TextField, string][] }[] = [
  {
    title: "Jméno",
    fields: [["given", "Jméno"], ["surname", "Příjmení"], ["birth_surname", "Rodné příjmení"], ["titles", "Tituly"], ["ident", "ID"]],
  },
  {
    title: "Narození a úmrtí",
    fields: [["birth_place", "Místo narození"], ["baptism_place", "Místo křtu"], ["godparents", "Kmotři"], ["death_place", "Místo úmrtí"], ["burial_place", "Místo pohřbení"], ["death_cause", "Příčina úmrtí"]],
  },
  {
    title: "Sňatek",
    fields: [["marriage_place", "Místo sňatku"], ["officiant", "Oddávající"], ["witnesses", "Svědci"]],
  },
  {
    title: "Život",
    fields: [["residence", "Bydliště"], ["education", "Vzdělání"], ["occupation", "Povolání"], ["religion", "Vyznání"], ["nationality", "Národnost"], ["citizenship", "Státní občanství"]],
  },
  {
    title: "Ostatní",
    fields: [["contacts", "Kontakty"], ["custom", "Vlastní údaje"], ["notes", "Poznámky"], ["registry", "Matriky"]],
  },
];

export const DATE_FIELDS: [DateField, string][] = [
  ["birth", "Narození"],
  ["baptism", "Křest"],
  ["death", "Úmrtí"],
  ["burial", "Pohřeb"],
  ["marriage", "Sňatek"],
  ["divorce", "Rozvod"],
];

const FIELD_LABELS: Record<string, string> = Object.fromEntries([
  ...TEXT_FIELDS.flatMap((g) => g.fields),
  ...DATE_FIELDS,
]);
export const fieldLabel = (code: string) => FIELD_LABELS[code] ?? code;

// ── Skupiny ──

export interface GroupInfo {
  id: number;
  name: string;
  members: number;
  /** Počet uzamčených členů. */
  locked: number;
}

export type Expand = "ancestors" | "descendants" | "partners" | "siblings";
export const EXPANDS: [Expand, string][] = [
  ["ancestors", "předky"],
  ["descendants", "potomky"],
  ["partners", "partnery"],
  ["siblings", "sourozence"],
];

export type GroupFill = "men" | "women" | "invert" | { surname_starts: string } | { relatives: Expand };

export type FillField =
  | "birth_place" | "death_place" | "burial_place"
  | "residence" | "education" | "occupation"
  | "religion" | "nationality" | "citizenship";

export const FILL_FIELDS: [FillField, string][] = [
  ["birth_place", "Místo narození"],
  ["death_place", "Místo úmrtí"],
  ["burial_place", "Místo pohřbení"],
  ["residence", "Bydliště (přidat)"],
  ["education", "Vzdělání (přidat)"],
  ["occupation", "Povolání (přidat)"],
  ["religion", "Vyznání"],
  ["nationality", "Národnost"],
  ["citizenship", "Státní občanství"],
];

export interface FillReport {
  changed: number;
  skipped_locked: number;
  skipped_living: number;
}

// ── Kontrola rodokmenu ──

export interface TreeIssue {
  person: PersonRef;
  kind: "date" | "life" | "parents" | "union" | "name" | "duplicate" | "cycle";
  message: string;
}

export const ISSUE_KINDS: Record<TreeIssue["kind"], string> = {
  date: "Zápis data",
  life: "Údaje osoby",
  parents: "Rodiče a děti",
  union: "Svazky",
  name: "Jméno",
  duplicate: "Možné duplicity",
  cycle: "Chybné propojení",
};

export function errorText(e: unknown): string {
  return (e as { message?: string })?.message ?? String(e);
}

export function fold(s: string): string {
  return s.normalize("NFD").replace(/[\u0300-\u036f]/g, "").replace(/[łŁ]/g, "l").toLowerCase();
}

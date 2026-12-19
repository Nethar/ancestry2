// Typy přehledu Co mi v rodokmenu chybí (jádro: atavia_core::research::gaps).
import type { PersonRef } from "$lib/types";
import type { Archive } from "../online-search/types";

export interface GenerationStat {
  generation: number;
  expected: number;
  known: number;
}

export interface LineEnd {
  person: PersonRef;
  generation: number;
  missing_father: boolean;
  missing_mother: boolean;
  birth_year: number | null;
  place: string;
  archive: Archive | null;
}

export interface TreeGaps {
  root: PersonRef;
  generations: GenerationStat[];
  ancestors: number;
  ends: LineEnd[];
  no_birth_date: PersonRef[];
  no_birth_place: PersonRef[];
  no_death_date: PersonRef[];
  no_sources: PersonRef[];
}

export type GapList = "ends" | "no_birth_date" | "no_birth_place" | "no_death_date" | "no_sources";
export const GAP_LISTS: GapList[] = ["ends", "no_birth_date", "no_birth_place", "no_death_date", "no_sources"];

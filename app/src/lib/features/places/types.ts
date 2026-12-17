// Typy Správy míst (odpovídají ancestry_core::places).

export interface PlaceName {
  name: string;
  lang: string;
  from_year: number | null;
  to_year: number | null;
}

export interface PlaceData {
  name: string;
  kind: string;
  lat: number | null;
  lon: number | null;
  parent: number | null;
  note: string;
  names: PlaceName[];
}

export interface PlaceInfo {
  id: number;
  data: PlaceData;
  /** Názvy nadřazených míst od nejbližšího. */
  parents: string[];
  events: number;
  persons: number;
}

export interface PlaceUse {
  person: number;
  name: string;
  kind: string;
  date: string;
}

/** Druhy míst v pořadí nabídky (kódy z jádra). */
export const PLACE_KINDS = [
  "country",
  "region",
  "district",
  "town",
  "village",
  "part",
  "parish",
  "church",
  "cemetery",
  "address",
  "other",
] as const;

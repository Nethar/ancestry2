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
  /** Podřazené místo, kde se událost stala (prázdné u místa samotného). */
  place: string;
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

/** Místo ze seznamu obcí ČR a SR (ancestry_core::places::gazetteer). */
export interface GazetteerHit {
  name: string;
  lat: number;
  lon: number;
  kind: string;
  district: string;
  region: string;
  country: string;
  population: number;
  names: PlaceName[];
}

export interface CoordinateProposal {
  place: number;
  place_name: string;
  events: number;
  hit: GazetteerHit;
  ambiguous: boolean;
}

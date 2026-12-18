// Typy Správy míst (odpovídají atavia_core::places).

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

/** Místo ze seznamu obcí ČR a SR (atavia_core::places::gazetteer). */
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
  /** Nejpravděpodobnější obec. */
  hit: GazetteerHit;
  ambiguous: boolean;
  /** U víc obcí téhož jména všechny možnosti (navržená první). */
  options: GazetteerHit[];
  /** Navržená obec je nejblíž ostatním místům rodokmenu. */
  nearest: boolean;
  /** Číslo domu oddělené od názvu („Sloupnice 303“ → „303“). */
  house: string | null;
  /** Název bez čísla domu. */
  base_name: string;
}

/** Doplnění souřadnic (atavia_core::places::gazetteer::CoordinateItem). */
export interface CoordinateItem {
  place: number;
  lat: number;
  lon: number;
  kind: string;
  /** Obec, pod kterou se místo (dům) zařadí. */
  municipality: { name: string; lat: number; lon: number; kind: string } | null;
}

/** Adresa z registru adres ČÚZK. */
export interface AddressHit {
  label: string;
  lat: number;
  lon: number;
}

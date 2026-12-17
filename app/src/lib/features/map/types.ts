// Typy mapy (odpovídají ancestry_core::places::map).

export interface MapEvent {
  person: number;
  name: string;
  kind: string;
  year: number | null;
}

export interface MapPlace {
  id: number;
  name: string;
  lat: number;
  lon: number;
  inherited: boolean;
  events: MapEvent[];
}

export interface MapPath {
  person: number;
  name: string;
  places: number[];
}

export interface MapData {
  places: MapPlace[];
  paths: MapPath[];
  /** Místa bez souřadnic: [název, počet událostí]. */
  missing: [string, number][];
}

/** Bod na mapě. */
export interface MapPoint {
  id: number;
  name: string;
  lat: number;
  lon: number;
  count: number;
  inherited: boolean;
}

/** Skupiny druhů událostí, které jde na mapě zapnout a vypnout. */
export const KIND_GROUPS: Record<string, string[]> = {
  birth: ["birth", "baptism", "adult_christening"],
  marriage: ["marriage", "divorce", "engagement", "marriage_banns"],
  residence: ["residence", "occupation", "education", "census", "emigration", "immigration", "naturalization"],
  death: ["death", "burial", "cremation"],
};

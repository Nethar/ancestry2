// Typy časové osy (shodné s jádrem, timeline/mod.rs).

export interface TimelinePerson {
  id: number;
  name: string;
  sex: "M" | "F" | "U" | string;
  from: number;
  to: number;
  from_estimated: boolean;
  to_estimated: boolean;
  living: boolean;
  parents: number[];
  branch: number;
  depth: number;
}

export interface TimelineMarriage {
  a: number;
  b: number;
  year: number | null;
}

export interface TimelineData {
  persons: TimelinePerson[];
  marriages: TimelineMarriage[];
  skipped: number;
}

/** Historická událost v pozadí osy. Datum jako „RRRR“, „RRRR-MM“ nebo „RRRR-MM-DD“. */
export interface HistoryEvent {
  id: string;
  from: string;
  /** Prázdné u jednodenní události (zobrazí se jako svislá čára). */
  to: string;
  name: string;
  color: string;
}

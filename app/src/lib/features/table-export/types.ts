// Typy exportu tabulky (odpovídají ancestry_core::web::table).
import type { Selection } from "../web-export/types";

export interface ColumnInfo {
  column: string;
  label: string;
  default: boolean;
}

export interface TableOptions {
  columns: string[];
  selection: Selection;
  header: boolean;
}

export interface TablePreview {
  table: { header: string[]; rows: string[][] };
  total: number;
}

export type TableFormat = "xlsx" | "csv";
export type Delimiter = "semicolon" | "comma" | "tab" | "space";

/** Nastavení, které si okno pamatuje. */
export interface TableSettings {
  columns: string[] | null;
  selection: Selection;
  header: boolean;
  format: TableFormat;
  delimiter: Delimiter;
}

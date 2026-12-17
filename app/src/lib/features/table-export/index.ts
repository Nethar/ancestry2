import type { Feature } from "../types";
import TableExportDialog from "./TableExportDialog.svelte";

export const feature: Feature = {
  id: "table-export",
  label: "Tabulka (Excel, CSV)…",
  title: "Osoby do tabulky XLSX nebo CSV s volbou sloupců",
  menu: "export",
  order: 40,
  component: TableExportDialog,
};

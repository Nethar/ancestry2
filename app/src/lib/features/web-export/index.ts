import type { Feature } from "../types";
import WebExportDialog from "./WebExportDialog.svelte";

export const feature: Feature = {
  id: "web-export",
  label: "Webové stránky…",
  title: "Rodokmen jako webové stránky: seznamy, stránky osob, strom, místa, fotografie a statistika",
  menu: "export",
  order: 30,
  component: WebExportDialog,
};

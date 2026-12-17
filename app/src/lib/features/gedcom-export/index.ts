import type { Feature } from "../types";
import GedcomExport from "./GedcomExport.svelte";

export const feature: Feature = {
  id: "gedcom-export",
  label: "GEDCOM…",
  title: "Uložit rodokmen pro jiné programy (GEDCOM 5.5.1 nebo 7.0)",
  menu: "export",
  order: 10,
  component: GedcomExport,
};

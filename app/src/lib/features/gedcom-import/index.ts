import type { Feature } from "../types";
import GedcomImport from "./GedcomImport.svelte";

export const feature: Feature = {
  id: "gedcom-import",
  label: "GEDCOM…",
  title: "Načíst rodokmen z jiného programu (GEDCOM 5.5, 5.5.1, 7.0, GEDZIP)",
  menu: "file",
  order: 10,
  needsTree: false,
  component: GedcomImport,
};

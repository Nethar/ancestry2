import type { Feature } from "../types";
import BulkDeleteDialog from "./BulkDeleteDialog.svelte";

export const feature: Feature = {
  id: "bulk",
  label: "Hromadné mazání…",
  title: "Smazat více osob najednou (s výběrem předků, potomků, skupiny …)",
  menu: "tools",
  order: 40,
  component: BulkDeleteDialog,
};

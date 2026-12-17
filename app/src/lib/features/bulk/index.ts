import type { Feature } from "../types";
import BulkDeleteDialog from "./BulkDeleteDialog.svelte";
import { tx } from "./texts";

export const feature: Feature = {
  id: "bulk",
  get label() {
    return tx().menu;
  },
  get title() {
    return tx().menuTitle;
  },
  menu: "tools",
  order: 40,
  component: BulkDeleteDialog,
};

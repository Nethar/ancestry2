import type { Feature } from "../types";
import TableExportDialog from "./TableExportDialog.svelte";
import { tx } from "./texts";

export const feature: Feature = {
  id: "table-export",
  get label() {
    return tx().menu;
  },
  get title() {
    return tx().menuTitle;
  },
  menu: "export",
  order: 40,
  component: TableExportDialog,
};

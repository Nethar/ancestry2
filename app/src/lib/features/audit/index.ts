import type { Feature } from "../types";
import AuditDialog from "./AuditDialog.svelte";
import { tx } from "./texts";

export const feature: Feature = {
  id: "audit",
  get label() {
    return tx().menu;
  },
  get title() {
    return tx().menuTitle;
  },
  menu: "tools",
  order: 30,
  component: AuditDialog,
};

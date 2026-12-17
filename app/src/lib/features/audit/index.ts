import type { Feature } from "../types";
import AuditDialog from "./AuditDialog.svelte";

export const feature: Feature = {
  id: "audit",
  label: "Kontrola rodokmenu…",
  title: "Najde nesmyslná data a časové rozpory v celém rodokmenu",
  menu: "tools",
  order: 30,
  component: AuditDialog,
};

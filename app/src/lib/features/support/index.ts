import type { Feature } from "../types";
import SupportDialog from "./SupportDialog.svelte";

export const feature: Feature = {
  id: "support",
  label: "Podpořte Ancestry",
  title: "Jak můžete program podpořit",
  menu: "tools",
  order: 1010,
  needsTree: false,
  component: SupportDialog,
};

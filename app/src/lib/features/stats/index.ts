import type { Feature } from "../types";
import StatsDialog from "./StatsDialog.svelte";
import { tx } from "./texts";

export const feature: Feature = {
  id: "stats",
  get label() {
    return tx().menu;
  },
  get title() {
    return tx().menuTitle;
  },
  menu: "tools",
  order: 20,
  component: StatsDialog,
};

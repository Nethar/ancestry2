import type { Feature } from "../types";
import MapDialog from "./MapDialog.svelte";
import { tx } from "./texts";

export const feature: Feature = {
  id: "map",
  get label() {
    return tx().menu;
  },
  get title() {
    return tx().menuTitle;
  },
  menu: "tools",
  order: 26,
  component: MapDialog,
};

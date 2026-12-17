import type { Feature } from "../types";
import PlacesDialog from "./PlacesDialog.svelte";
import { tx } from "./texts";

export const feature: Feature = {
  id: "places",
  get label() {
    return tx().menu;
  },
  get title() {
    return tx().menuTitle;
  },
  menu: "tools",
  order: 25,
  component: PlacesDialog,
};

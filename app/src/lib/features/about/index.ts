import type { Feature } from "../types";
import AboutDialog from "./AboutDialog.svelte";
import { tx } from "./texts";

export const feature: Feature = {
  id: "about",
  get label() {
    return tx().menu;
  },
  get title() {
    return tx().menuTitle;
  },
  menu: "tools",
  order: 1000,
  needsTree: false,
  component: AboutDialog,
};

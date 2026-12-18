import type { Feature } from "../types";
import SearchDialog from "./SearchDialog.svelte";
import { tx } from "./texts";

export const feature: Feature = {
  id: "search",
  get label() {
    return tx().menu;
  },
  get title() {
    return tx().menuTitle;
  },
  menu: "tools",
  panel: true,
  order: 10,
  component: SearchDialog,
};

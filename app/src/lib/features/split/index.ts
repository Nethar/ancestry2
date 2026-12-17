import type { Feature } from "../types";
import SplitDialog from "./SplitDialog.svelte";
import { tx } from "./texts";

export const feature: Feature = {
  id: "split",
  get label() {
    return tx().menu;
  },
  get title() {
    return tx().menuTitle;
  },
  menu: "file",
  order: 90,
  component: SplitDialog,
};

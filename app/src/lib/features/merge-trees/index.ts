import type { Feature } from "../types";
import MergeDialog from "./MergeDialog.svelte";
import { tx } from "./texts";

export const feature: Feature = {
  id: "merge-trees",
  get label() {
    return tx().menu;
  },
  get title() {
    return tx().menuTitle;
  },
  menu: "file",
  order: 50,
  component: MergeDialog,
};

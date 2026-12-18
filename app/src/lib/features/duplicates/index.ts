// Možné duplicity v rodokmenu a sloučení dvou osob (Nástroje a tlačítko na kartě osoby).
import type { Feature } from "../types";
import DuplicatesDialog from "./DuplicatesDialog.svelte";
import MergeWithDialog from "./MergeWithDialog.svelte";
import { tx } from "./texts";

export const feature: Feature = {
  id: "duplicates",
  get label() {
    return tx().menu;
  },
  get title() {
    return tx().menuTitle;
  },
  menu: "tools",
  panel: true,
  order: 35,
  component: DuplicatesDialog,
};

export const moreFeatures: Feature[] = [
  {
    id: "duplicates-merge-with",
    get label() {
      return tx().cardButton;
    },
    get title() {
      return tx().cardButtonTitle;
    },
    menu: "person",
    order: 80,
    component: MergeWithDialog,
  },
];

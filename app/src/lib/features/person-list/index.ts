import type { Feature } from "../types";
import PersonListDialog from "./PersonListDialog.svelte";
import { tx } from "./texts";

export const feature: Feature = {
  id: "person-list",
  get label() {
    return tx().menu;
  },
  get title() {
    return tx().menuTitle;
  },
  menu: "tools",
  order: 30,
  component: PersonListDialog,
};

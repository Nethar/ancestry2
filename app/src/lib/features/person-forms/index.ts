import type { Feature } from "../types";
import PersonFormsDialog from "./PersonFormsDialog.svelte";
import { tx } from "./texts";

export const feature: Feature = {
  id: "person-forms",
  get label() {
    return tx().menu;
  },
  get title() {
    return tx().menuTitle;
  },
  menu: "export",
  order: 60,
  component: PersonFormsDialog,
};

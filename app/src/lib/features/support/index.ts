import type { Feature } from "../types";
import Reminder from "./Reminder.svelte";
import SupportDialog from "./SupportDialog.svelte";
import { tx } from "./texts";

export const feature: Feature = {
  id: "support",
  get label() {
    return tx().menu;
  },
  get title() {
    return tx().menuTitle;
  },
  menu: "tools",
  order: 1010,
  needsTree: false,
  component: SupportDialog,
};

/** Připomenutí po třech měsících používání. */
export const background = Reminder;

// Co mi v rodokmenu chybí: přehled v nabídce Přehledy (v levém sloupci).
import type { Feature } from "../types";
import GapsPanel from "./GapsPanel.svelte";
import { tx } from "./texts";

export const feature: Feature = {
  id: "gaps",
  get label() {
    return tx().menu;
  },
  get title() {
    return tx().menuTitle;
  },
  menu: "tools",
  order: 29,
  panel: true,
  component: GapsPanel,
};

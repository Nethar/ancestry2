// Prameny a citace: správa pramenů v nabídce Nástroje; na pozadí drží seznam
// pramenů aktuální pro formulář a kartu osoby.
import type { Feature } from "../types";
import SourcesDialog from "./SourcesDialog.svelte";
import SourcesSync from "./SourcesSync.svelte";
import { tx } from "./texts";

export const feature: Feature = {
  id: "sources",
  get label() {
    return tx().menu;
  },
  get title() {
    return tx().menuTitle;
  },
  menu: "tools",
  order: 25,
  component: SourcesDialog,
};

export const background = SourcesSync;

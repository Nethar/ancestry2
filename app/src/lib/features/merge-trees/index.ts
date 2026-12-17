import type { Feature } from "../types";
import MergeDialog from "./MergeDialog.svelte";

export const feature: Feature = {
  id: "merge-trees",
  label: "Spojit s jiným rodokmenem…",
  title: "Připojí osoby, svazky, fotky a soubory z jiného rodokmenu; shodné osoby se spojí",
  menu: "file",
  order: 50,
  component: MergeDialog,
};

import type { Feature } from "../types";
import StatsDialog from "./StatsDialog.svelte";

export const feature: Feature = {
  id: "stats",
  label: "Statistika",
  title: "Počty, věky, rekordy, měsíce a dny, četnosti jmen a příjmení",
  menu: "tools",
  order: 20,
  component: StatsDialog,
};

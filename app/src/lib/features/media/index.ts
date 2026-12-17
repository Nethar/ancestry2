import type { Feature } from "../types";
import MediaManager from "./MediaManager.svelte";

export const feature: Feature = {
  id: "media",
  label: "Fotky a soubory",
  title: "Všechny fotky, dokumenty a soubory rodokmenu, chybějící soubory a záměna cest",
  menu: "tools",
  order: 40,
  component: MediaManager,
};

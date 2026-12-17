import type { Feature } from "../types";
import CustomLabelsFeature from "./CustomLabelsFeature.svelte";

export const feature: Feature = {
  id: "person-fields",
  label: "Názvy vlastních údajů",
  title: "Pojmenovat vlastní údaje osob (např. Výška, Číslo hrobu)",
  menu: "tools",
  order: 70,
  component: CustomLabelsFeature,
};

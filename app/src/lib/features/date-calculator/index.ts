import type { Feature } from "../types";
import DateCalculator from "./DateCalculator.svelte";

export const feature: Feature = {
  id: "date-calculator",
  label: "Kalkulačka dat",
  title: "Rozdíl mezi daty, datum plus nebo minus doba, den v týdnu",
  menu: "tools",
  order: 40,
  needsTree: false,
  component: DateCalculator,
};

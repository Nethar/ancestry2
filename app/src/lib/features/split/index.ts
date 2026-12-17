import type { Feature } from "../types";
import SplitDialog from "./SplitDialog.svelte";

export const feature: Feature = {
  id: "split",
  label: "Nový rodokmen z vybraných osob…",
  title: "Oddělit část rodokmenu do nového souboru",
  menu: "file",
  order: 90,
  component: SplitDialog,
};

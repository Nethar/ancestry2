import type { Feature } from "../types";
import AboutDialog from "./AboutDialog.svelte";

export const feature: Feature = {
  id: "about",
  label: "O programu",
  title: "Verze, autor a licence",
  menu: "tools",
  order: 1000,
  needsTree: false,
  component: AboutDialog,
};

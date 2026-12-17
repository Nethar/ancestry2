import type { Feature } from "../types";
import SearchDialog from "./SearchDialog.svelte";

export const feature: Feature = {
  id: "search",
  label: "Hledat…",
  title: "Rozšířené hledání ve zvolených údajích a v datech",
  menu: "tools",
  order: 10,
  component: SearchDialog,
};

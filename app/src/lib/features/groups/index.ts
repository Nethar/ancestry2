import type { Feature } from "../types";
import GroupsDialog from "./GroupsDialog.svelte";

export const feature: Feature = {
  id: "groups",
  label: "Skupiny…",
  title: "Správce skupin: vytvořit, naplnit, hromadně vyplnit údaj, uzamknout",
  menu: "tools",
  order: 20,
  component: GroupsDialog,
};

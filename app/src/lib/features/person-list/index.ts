import type { Feature } from "../types";
import PersonListDialog from "./PersonListDialog.svelte";

export const feature: Feature = {
  id: "person-list",
  label: "Seznam osob po generacích",
  title: "Seznam osob po generacích, abecedně nebo chronologicky; tisk, PDF a Excel",
  menu: "tools",
  order: 30,
  component: PersonListDialog,
};

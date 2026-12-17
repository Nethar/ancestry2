import type { Feature } from "../types";
import UpdateCheck from "./UpdateCheck.svelte";

export const feature: Feature = {
  id: "update-check",
  label: "Zkontrolovat aktualizace…",
  title: "Zjistit, zda je k dispozici nová verze",
  menu: "tools",
  order: 990,
  needsTree: false,
  component: UpdateCheck,
};

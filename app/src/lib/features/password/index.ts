import type { Feature } from "../types";
import PasswordDialog from "./PasswordDialog.svelte";
import { texts } from "./texts";

export const feature: Feature = {
  id: "password",
  label: texts.menu,
  title: texts.menuTitle,
  menu: "tools",
  order: 90,
  component: PasswordDialog,
};

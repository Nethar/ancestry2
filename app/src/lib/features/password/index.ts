import type { Feature } from "../types";
import PasswordDialog from "./PasswordDialog.svelte";
import { tx } from "./texts";

export const feature: Feature = {
  id: "password",
  get label() {
    return tx().menu;
  },
  get title() {
    return tx().menuTitle;
  },
  menu: "tools",
  order: 90,
  component: PasswordDialog,
};

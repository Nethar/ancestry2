import type { Feature } from "../types";
import HelpBackground from "./HelpBackground.svelte";
import HelpLink from "./HelpLink.svelte";
import TipDialog from "./TipDialog.svelte";
import { texts } from "./texts";

export const feature: Feature = {
  id: "help",
  label: texts.tipMenu,
  title: texts.tipMenuTitle,
  menu: "tools",
  order: 190,
  needsTree: false,
  component: TipDialog,
};

/** Druhá položka: nápověda na webu. */
const helpLink: Feature = {
  id: "help-link",
  label: texts.helpMenu,
  title: texts.helpTitle,
  menu: "tools",
  order: 195,
  needsTree: false,
  component: HelpLink,
};

export const moreFeatures = [helpLink];
export const background = HelpBackground;

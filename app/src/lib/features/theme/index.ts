// Motiv vzhledu: oddíl v Nastavení (Výchozí, Rodinná kronika, Čitelný).
import type { SettingsSection } from "../types";
import ThemeSettings from "./ThemeSettings.svelte";
import { tx } from "./texts";
import { applyTheme, savedTheme } from "./theme";

// uložený motiv platí hned po spuštění
applyTheme(savedTheme());

export const settings: SettingsSection[] = [
  {
    id: "theme",
    get label() {
      return tx().title;
    },
    order: 5,
    component: ThemeSettings,
  },
];

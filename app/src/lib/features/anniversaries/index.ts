import { invoke } from "@tauri-apps/api/core";
import type { Feature } from "../types";
import AnniversariesDialog from "./AnniversariesDialog.svelte";
import { loadSettings, today, type Anniversary } from "./calendar";
import { reminder } from "./state";

export const feature: Feature = {
  id: "anniversaries",
  label: "Výročí a kalendář",
  title: "Výročí narození, úmrtí a svateb, kalendář výročí do PDF a .ics",
  menu: "tools",
  order: 10,
  component: AnniversariesDialog,
  // Po otevření rodokmenu připomene dnešní a nejbližší výročí (dá se vypnout).
  async onTreeOpened() {
    const s = loadSettings();
    if (!s.remind) return false;
    const list = await invoke<Anniversary[]>("calendar_upcoming", {
      today: today(),
      days: s.remindDays,
      filter: s.remindFilter,
    });
    reminder.list = list.length ? list : null;
    return list.length > 0;
  },
};

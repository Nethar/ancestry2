// Na Macu patří nabídky do systémové lišty nahoře na obrazovce, ne do okna programu.
// Systémová lišta se staví ze stejného rozložení (layout.ts) jako lišta v okně, takže se
// nic neudržuje dvakrát. Na Windows a Linuxu zůstává lišta v okně (MenuBar.svelte).
import { Menu, type MenuItemOptions, type PredefinedMenuItemOptions, type SubmenuOptions } from "@tauri-apps/api/menu";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { t } from "$lib/i18n";
import type { MenuEntry, TopMenu } from "./types";

type Item = MenuItemOptions | SubmenuOptions | PredefinedMenuItemOptions;

/** Program běží na Macu (tam má nabídky v systémové liště). */
export const nativeMenus = typeof navigator !== "undefined" && /Mac/.test(navigator.platform) && "__TAURI_INTERNALS__" in window;

/** Zkratky, které na Macu obsluhuje systémová lišta (hlavní okno je pak samo neobsluhuje). */
export const nativeShortcut = (e: KeyboardEvent) =>
  nativeMenus &&
  !e.altKey &&
  ((e.metaKey && !e.ctrlKey && ["n", "o", ",", "z"].includes(e.key.toLowerCase())) ||
    (e.ctrlKey && !e.metaKey && !e.shiftKey && e.key.toLowerCase() === "w"));

/** Kurzor je v textovém poli: Zpět a Znovu pak patří psanému textu, ne rodokmenu. */
function typing(): boolean {
  const el = document.activeElement as HTMLElement | null;
  return !!el?.closest("input, textarea, select, [contenteditable]");
}

const sep: PredefinedMenuItemOptions = { item: "Separator" };

function convert(entry: MenuEntry): Item {
  if (entry.separator) return sep;
  // systémová nabídka neumí šedý text, doplněk (např. složka rodokmenu) jde za pomlčku
  const label = entry.detail ? `${entry.label} — ${entry.detail}` : entry.label;
  const text = entry.badge ? `${label} (${entry.badge})` : label;
  if (entry.submenu) return { text, enabled: !entry.disabled, items: entry.submenu.map(convert) };
  let action = entry.action;
  let enabled = !entry.disabled;
  // ⌘Z v textovém poli vrací psaní, jinak krok v rodokmenu
  if (entry.id === "undo" || entry.id === "redo") {
    const own = entry.action;
    const cmd = entry.id;
    enabled = true;
    action = () => (typing() ? document.execCommand(cmd) : !entry.disabled && own?.());
  }
  return { text, enabled, accelerator: entry.accel, action: action ? () => action() : undefined };
}

/** Sestaví systémovou lištu z nabídek okna. */
function build(menus: TopMenu[]): Item[] {
  const m = t().menu;
  const all = menus.flatMap((x) => x.items);
  const pick = (pred: (e: MenuEntry) => boolean) => all.find((e) => !e.separator && pred(e));
  const settings = pick((e) => !e.separator && e.id === "settings");
  const about = pick((e) => !e.separator && e.feature === "about");
  const undo = pick((e) => !e.separator && e.id === "undo");
  const redo = pick((e) => !e.separator && e.id === "redo");
  // Nastavení a O programu patří na Macu do nabídky programu, Zpět a Znovu do Úprav
  const moved = new Set([settings, about, undo, redo]);
  const strip = (items: MenuEntry[]): MenuEntry[] => {
    const out: MenuEntry[] = [];
    for (const i of items) {
      if (moved.has(i)) continue;
      if (i.separator && (!out.length || out[out.length - 1].separator)) continue;
      out.push(i);
    }
    while (out.length && out[out.length - 1].separator) out.pop();
    return out;
  };
  const appMenu: SubmenuOptions = {
    text: "Atavia 2",
    items: [
      ...(about ? [convert(about), sep] : []),
      ...(settings ? [convert(settings), sep] : []),
      { item: "Services", text: m.services },
      sep,
      { item: "Hide", text: m.hide },
      { item: "HideOthers", text: m.hideOthers },
      { item: "ShowAll", text: m.showAll },
      sep,
      // zavřením okna se program zeptá na neuložené změny jako při zavření křížkem
      { text: m.quit, accelerator: "CmdOrCtrl+Q", action: () => void getCurrentWindow().close() },
    ],
  };
  const edit: SubmenuOptions = {
    text: m.edit,
    items: [
      ...(undo ? [convert(undo)] : []),
      ...(redo ? [convert(redo)] : []),
      sep,
      { item: "Cut", text: m.cut },
      { item: "Copy", text: m.copy },
      { item: "Paste", text: m.paste },
      { item: "SelectAll", text: m.selectAll },
    ],
  };
  const windowMenu: SubmenuOptions = {
    text: m.window,
    items: [
      { item: "Minimize", text: m.minimize },
      { item: "Maximize", text: m.zoom },
    ],
  };
  const top = menus.map((x): SubmenuOptions => ({
    text: x.badge ? `${x.label} (${x.badge})` : x.label,
    items: strip(x.items).map(convert),
  }));
  // pořadí jako v mac programech: program, Soubor, Úpravy, ostatní, Okno, Nápověda
  const help = top.pop()!;
  return [appMenu, top[0], edit, ...top.slice(1), windowMenu, help];
}

let current: Menu | null = null;
let pending: TopMenu[] | null = null;
let running = false;

/** Nastaví systémovou lištu podle nabídek okna (volá se po každé změně, staví se jen poslední stav). */
export async function setNativeMenus(menus: TopMenu[]) {
  pending = menus;
  if (running) return;
  running = true;
  try {
    while (pending) {
      const next = pending;
      pending = null;
      const menu = await Menu.new({ items: build(next) });
      await menu.setAsAppMenu();
      const old = current;
      current = menu;
      await old?.close();
    }
  } catch (e) {
    console.error("systémová lišta", e);
  } finally {
    running = false;
  }
}

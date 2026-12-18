// Rozložení horní lišty: které funkce patří do které nabídky a v jakém pořadí.
//
// Funkce z registru (features/<funkce>/index.ts) se sem zapisují svým id. Funkce,
// která tu ještě uvedená není, se ukáže sama podle svého `menu`:
//   "file" → Soubor › Importovat, "export" → Soubor › Exportovat, "tools" → Přehledy.
// Nová funkce tedy v nabídce nikdy nechybí; zařazení na lepší místo je jen úprava tohoto souboru.
import { features } from "$lib/features/registry";
import type { Feature } from "$lib/features/types";
import { t } from "$lib/i18n";
import { tidy, type MenuEntry, type TopMenu } from "./types";

/** Vestavěné příkazy hlavního okna (nejsou to funkce z registru). */
export interface MenuActions {
  newTree: () => void;
  open: () => void;
  close: () => void;
  openRecent: (path: string) => void;
  treeInfo: () => void;
  history: () => void;
  settings: () => void;
  feature: (f: Feature) => void;
}

export interface MenuState {
  hasTree: boolean;
  busy: boolean;
  /** Lze se vrátit v historii změn (Zpět nebo Znovu). */
  hasHistory: boolean;
  recent: { path: string; name: string }[];
  /** Počet upozornění z převodu rodokmenu (ukazuje se u Údajů o rodokmenu). */
  warnings: number;
}

/** Zvláštní místa v rozložení. */
type Slot = "-" | "#new" | "#open" | "#recent" | "#close" | "#import" | "#export" | "#treeInfo" | "#history" | "#settings" | "#tools";

/** Pořadí položek; "-" je oddělovač, ostatní řetězce jsou id funkcí. */
const LAYOUT: Record<"file" | "tree" | "views" | "help", (Slot | string)[]> = {
  file: ["#new", "#open", "#recent", "#close", "-", "#import", "#export", "split", "-", "password", "#settings"],
  tree: [
    "#treeInfo", "#history", "-",
    "sources", "places", "media", "groups", "person-fields", "-",
    "audit", "duplicates", "bulk",
  ],
  views: ["search", "-", "map", "timeline", "stats", "anniversaries", "person-list", "#tools", "-", "date-calculator"],
  help: ["help-link", "help", "-", "update-check", "support", "-", "about"],
};

const isMac = typeof navigator !== "undefined" && /Mac/.test(navigator.platform);
/** Zkratka s Ctrl, na Macu s ⌘. */
const mod = (key: string) => (isMac ? `⌘${key}` : `Ctrl+${key}`);

export function buildMenus(s: MenuState, a: MenuActions): TopMenu[] {
  const m = t().menu;
  const placed = new Set(Object.values(LAYOUT).flat());
  const byId = new Map(features.map((f) => [f.id, f]));

  const featureItem = (f: Feature): MenuEntry => ({
    label: f.label,
    title: f.title,
    feature: f.id,
    disabled: !s.hasTree && f.needsTree !== false,
    action: () => a.feature(f),
  });
  const unplaced = (menu: Feature["menu"]) => features.filter((f) => f.menu === menu && !placed.has(f.id)).map(featureItem);
  const sub = (label: string, items: MenuEntry[]): MenuEntry => ({
    label,
    submenu: items,
    disabled: items.every((i) => i.separator || i.disabled),
  });

  const slot = (id: string): MenuEntry[] => {
    switch (id) {
      case "-":
        return [{ separator: true }];
      case "#new":
        return [{ label: m.newTree, shortcut: mod("N"), disabled: s.busy, action: a.newTree }];
      case "#open":
        return [{ label: m.open, shortcut: mod("O"), disabled: s.busy, action: a.open }];
      case "#recent":
        return [
          sub(
            m.recent,
            s.recent.map((r) => ({ label: r.name || r.path, title: r.path, disabled: s.busy, action: () => a.openRecent(r.path) })),
          ),
        ];
      case "#close":
        return [{ label: m.close, shortcut: isMac ? "⌃W" : "Ctrl+W", disabled: !s.hasTree || s.busy, action: a.close }];
      case "#import":
        return [sub(m.import, unplaced("file"))];
      case "#export":
        return [sub(m.export, unplaced("export"))];
      case "#treeInfo":
        return [{ label: m.treeInfo, disabled: !s.hasTree, badge: s.warnings || undefined, action: a.treeInfo }];
      case "#history":
        return [{ label: m.history, disabled: !s.hasHistory, action: a.history }];
      case "#settings":
        return [{ label: m.settings, shortcut: mod(","), action: a.settings }];
      case "#tools":
        return unplaced("tools");
      default: {
        const f = byId.get(id);
        return f ? [featureItem(f)] : [];
      }
    }
  };
  const menu = (id: keyof typeof LAYOUT, label: string, badge?: number): TopMenu => ({
    id,
    label,
    badge,
    items: tidy(LAYOUT[id].flatMap(slot)),
  });
  return [
    menu("file", m.file),
    menu("tree", m.tree, s.warnings || undefined),
    menu("views", m.views),
    menu("help", m.help),
  ];
}

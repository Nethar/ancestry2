// Rozvržení hlavního okna (šířka seznamu osob), pamatuje se mezi spuštěními.

const KEY = "layout";
export const LIST_WIDTH = 352; // 22rem

export interface Layout {
  listWidth: number;
}

export function loadLayout(): Layout {
  try {
    const saved = JSON.parse(localStorage.getItem(KEY) ?? "{}") as Partial<Layout>;
    const w = Number(saved.listWidth);
    return { listWidth: w >= 150 && w <= 2000 ? w : LIST_WIDTH };
  } catch {
    return { listWidth: LIST_WIDTH };
  }
}

export function saveLayout(layout: Layout) {
  localStorage.setItem(KEY, JSON.stringify(layout));
}

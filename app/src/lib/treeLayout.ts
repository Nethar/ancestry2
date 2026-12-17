// Rozvržení stromu: předci nad osobou (otec vlevo, matka vpravo),
// potomci pod ní (partneři vedle osoby, děti pod svazkem).
import type { PersonRef, TreeFamily, TreeGraph } from "./types";

export const BOX_W = 176;
export const BOX_H = 66;
const GAP_X = 18;
const GAP_Y = 64;

export interface NodeBox {
  key: string;
  person: PersonRef;
  x: number;
  y: number;
  root: boolean;
  /** Má rodiče v rodokmenu (zobrazené, sbalené nebo mimo výřez). */
  hasParents: boolean;
  /** Má potomky nebo partnery (zobrazené, sbalené nebo mimo výřez). */
  hasChildren: boolean;
  parentsShown: boolean;
  childrenShown: boolean;
}

export interface Edge {
  key: string;
  d: string;
  /** Spojnice partnerů (svazek), jinak rodič – dítě. */
  union?: boolean;
}

export interface Layout {
  nodes: NodeBox[];
  edges: Edge[];
  width: number;
  height: number;
  minX: number;
  minY: number;
}

export interface LayoutOptions {
  ancestors: boolean;
  descendants: boolean;
  collapsedUp: Set<number>;
  collapsedDown: Set<number>;
}

export function layoutTree(g: TreeGraph, opt: LayoutOptions): Layout {
  const people = new Map(g.people.map((p) => [p.id, p]));
  const parentFamily = new Map<number, TreeFamily>();
  const unions = new Map<number, TreeFamily[]>();
  for (const f of g.families) {
    for (const c of f.children) if (!parentFamily.has(c)) parentFamily.set(c, f);
    for (const p of [f.partner1, f.partner2]) {
      if (p === null) continue;
      if (!unions.has(p)) unions.set(p, []);
      unions.get(p)!.push(f);
    }
  }
  const moreUp = new Set(g.more_ancestors);
  const moreDown = new Set(g.more_descendants);

  const nodes: NodeBox[] = [];
  const edges: Edge[] = [];
  let counter = 0;

  function addNode(id: number, x: number, y: number, flags: Partial<NodeBox> = {}): NodeBox {
    const node: NodeBox = {
      key: `${id}-${counter++}`,
      person: people.get(id)!,
      x,
      y,
      root: false,
      hasParents: parentFamily.has(id) || moreUp.has(id),
      hasChildren: (unions.get(id)?.length ?? 0) > 0 || moreDown.has(id),
      parentsShown: false,
      childrenShown: false,
      ...flags,
    };
    nodes.push(node);
    return node;
  }

  // ---- potomci ----
  const downSeen = new Set<number>();

  function unionsOf(id: number): TreeFamily[] {
    if (!opt.descendants || opt.collapsedDown.has(id)) return [];
    return unions.get(id) ?? [];
  }

  function partnerOf(f: TreeFamily, id: number): number | null {
    return f.partner1 === id ? f.partner2 : f.partner1;
  }

  const widthCache = new Map<number, number>();
  function downWidth(id: number, stack: Set<number>): number {
    if (widthCache.has(id)) return widthCache.get(id)!;
    if (stack.has(id)) return BOX_W;
    stack.add(id);
    const us = unionsOf(id);
    const row = BOX_W * (1 + us.length) + GAP_X * us.length;
    let kids = 0;
    let count = 0;
    for (const f of us) {
      for (const c of f.children) {
        if (!people.has(c)) continue;
        kids += downWidth(c, stack);
        count++;
      }
    }
    if (count) kids += GAP_X * (count - 1);
    stack.delete(id);
    const w = Math.max(row, kids);
    widthCache.set(id, w);
    return w;
  }

  /** Umístí osobu s potomky do pásu začínajícího na x0. Vrací box osoby. */
  function placeDown(id: number, x0: number, y: number, isRoot: boolean): NodeBox {
    downSeen.add(id);
    const width = downWidth(id, new Set());
    const us = unionsOf(id);
    const row = BOX_W * (1 + us.length) + GAP_X * us.length;
    const rowX = x0 + (width - row) / 2;
    const node = addNode(id, rowX, y, { root: isRoot, childrenShown: us.length > 0 });

    // děti všech svazků v jednom řádku pod osobou
    const groups = us.map((f) => f.children.filter((c) => people.has(c)));
    let kidsWidth = 0;
    let count = 0;
    for (const grp of groups) {
      for (const c of grp) {
        kidsWidth += downWidth(c, new Set());
        count++;
      }
    }
    if (count) kidsWidth += GAP_X * (count - 1);
    let cx = x0 + (width - kidsWidth) / 2;
    const childY = y + BOX_H + GAP_Y;

    us.forEach((f, i) => {
      const px = rowX + (BOX_W + GAP_X) * (i + 1);
      const partner = partnerOf(f, id);
      const unionY = y + BOX_H / 2;
      if (partner !== null && people.has(partner)) {
        addNode(partner, px, y, { childrenShown: false, hasChildren: false });
      } else {
        // neznámý partner: prázdné místo
      }
      // spojnice svazku
      const lineFrom = i === 0 ? rowX + BOX_W : px - GAP_X;
      edges.push({ key: `u${f.id}-${id}`, d: `M${lineFrom},${unionY} H${px}`, union: true });

      const grp = groups[i];
      if (!grp.length) return;
      const ux = px - GAP_X / 2;
      const barY = childY - GAP_Y / 2;
      const kidCenters: number[] = [];
      for (const c of grp) {
        const w = downWidth(c, new Set());
        if (downSeen.has(c)) {
          // dítě už je ve stromu (např. svazek mezi příbuznými)
          cx += w + GAP_X;
          continue;
        }
        const child = placeDown(c, cx, childY, false);
        kidCenters.push(child.x + BOX_W / 2);
        cx += w + GAP_X;
      }
      if (!kidCenters.length) return;
      const left = Math.min(ux, ...kidCenters);
      const right = Math.max(ux, ...kidCenters);
      let d = `M${ux},${unionY} V${barY} M${left},${barY} H${right}`;
      for (const k of kidCenters) d += ` M${k},${barY} V${childY}`;
      edges.push({ key: `c${f.id}-${id}`, d });
    });
    return node;
  }

  // ---- předci ----
  function parentsOf(id: number): [number | null, number | null] | null {
    if (!opt.ancestors || opt.collapsedUp.has(id)) return null;
    const f = parentFamily.get(id);
    if (!f) return null;
    const ps = [f.partner1, f.partner2].map((p) => (p !== null && people.has(p) ? p : null));
    // otec vlevo, matka vpravo
    const female = (p: number | null) => p !== null && people.get(p)!.sex === "Female";
    if (female(ps[0]) && !female(ps[1])) ps.reverse();
    if (ps[0] === null && ps[1] === null) return null;
    return ps as [number | null, number | null];
  }

  const upCache = new Map<number, number>();
  function upWidth(id: number, stack: Set<number>): number {
    if (upCache.has(id)) return upCache.get(id)!;
    if (stack.has(id)) return BOX_W;
    stack.add(id);
    const ps = parentsOf(id);
    let w = BOX_W;
    if (ps) {
      const [a, b] = ps.map((p) => (p === null ? BOX_W : upWidth(p, stack)));
      w = Math.max(BOX_W, a + GAP_X + b);
    }
    stack.delete(id);
    upCache.set(id, w);
    return w;
  }

  /** Umístí předky osoby, jejíž box je na (x, y). */
  function placeUp(id: number, x: number, y: number, node: NodeBox, stack: Set<number>) {
    const ps = parentsOf(id);
    if (!ps || stack.has(id)) return;
    stack.add(id);
    node.parentsShown = true;
    const widths = ps.map((p) => (p === null ? BOX_W : upWidth(p, new Set())));
    const total = widths[0] + GAP_X + widths[1];
    const x0 = x + BOX_W / 2 - total / 2;
    const py = y - BOX_H - GAP_Y;
    const centers: number[] = [];
    ps.forEach((p, i) => {
      const bx = i === 0 ? x0 + (widths[0] - BOX_W) / 2 : x0 + widths[0] + GAP_X + (widths[1] - BOX_W) / 2;
      centers.push(bx + BOX_W / 2);
      if (p === null) return;
      const n = addNode(p, bx, py);
      placeUp(p, bx, py, n, stack);
    });
    const midY = py + BOX_H / 2;
    const childX = x + BOX_W / 2;
    const barY = y - GAP_Y / 2;
    // spojnice rodičů, svislice k dítěti
    const [l, r] = centers;
    const present = ps.map((p) => p !== null);
    let d = "";
    if (present[0] && present[1]) d += `M${l + BOX_W / 2},${midY} H${r - BOX_W / 2} `;
    const from = present[0] && present[1] ? (l + r) / 2 : present[0] ? l : r;
    const fromY = present[0] && present[1] ? midY : py + BOX_H;
    d += `M${from},${fromY} V${barY} H${childX} V${y}`;
    edges.push({ key: `p${id}`, d });
    stack.delete(id);
  }

  const rootNode = placeDown(g.root, 0, 0, true);
  placeUp(g.root, rootNode.x, rootNode.y, rootNode, new Set());

  let minX = Infinity;
  let minY = Infinity;
  let maxX = -Infinity;
  let maxY = -Infinity;
  for (const n of nodes) {
    minX = Math.min(minX, n.x);
    minY = Math.min(minY, n.y);
    maxX = Math.max(maxX, n.x + BOX_W);
    maxY = Math.max(maxY, n.y + BOX_H);
  }
  return { nodes, edges, minX, minY, width: maxX - minX, height: maxY - minY };
}

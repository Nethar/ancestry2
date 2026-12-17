// Rozvržení stromu: předci nad osobou (otec vlevo, matka vpravo),
// potomci pod ní (partneři vedle osoby, děti pod svazkem), sourozenci
// v řádku s osobou. U agnátního a kognátního vývodu jen jedna linie předků.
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
  /** Box v části předků (nad výchozí osobou). */
  ancestor?: boolean;
  /** Partner potomka (jen vedle svazku, bez vlastních větví). */
  partner?: boolean;
  /** Barva pozadí boxu (uložená zobrazení). */
  color?: string;
}

export interface Edge {
  key: string;
  d: string;
  /** Spojnice partnerů (svazek), jinak rodič – dítě. */
  union?: boolean;
}

/** Komentář (poznámka) na ploše uloženého zobrazení. */
export interface LayoutComment {
  key: string;
  x: number;
  y: number;
  w: number;
  h: number;
  lines: string[];
  color?: string;
}

export interface Layout {
  nodes: NodeBox[];
  edges: Edge[];
  comments?: LayoutComment[];
  width: number;
  height: number;
  minX: number;
  minY: number;
}

export type TreeLine = "all" | "agnatic" | "cognatic";

export interface LayoutOptions {
  ancestors: boolean;
  descendants: boolean;
  /** Sourozenci výchozí osoby s potomky (strom příbuzenstva). */
  siblings?: boolean;
  line?: TreeLine;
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
        addNode(partner, px, y, { childrenShown: false, hasChildren: false, partner: true });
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
  /** Zobrazení rodiče: dvojice [otec, matka] (jeden může chybět), nebo jen jeden v linii. */
  function parentsOf(id: number): (number | null)[] | null {
    if (!opt.ancestors || opt.collapsedUp.has(id)) return null;
    const f = parentFamily.get(id);
    if (!f) return null;
    const ps = [f.partner1, f.partner2].map((p) => (p !== null && people.has(p) ? p : null));
    const sex = (p: number | null) => (p === null ? null : people.get(p)!.sex);
    const line = opt.line ?? "all";
    if (line !== "all") {
      const [want, other, fallback] = line === "agnatic" ? ["Male", "Female", ps[0]] : ["Female", "Male", ps[1]];
      const chosen = ps.find((p) => sex(p) === want) ?? (sex(fallback) !== other ? fallback : null);
      return chosen === null || chosen === undefined ? null : [chosen];
    }
    // otec vlevo, matka vpravo
    if (sex(ps[0]) === "Female" && sex(ps[1]) !== "Female") ps.reverse();
    if (ps[0] === null && ps[1] === null) return null;
    return ps;
  }

  const upCache = new Map<number, number>();
  function upWidth(id: number, stack: Set<number>): number {
    if (upCache.has(id)) return upCache.get(id)!;
    if (stack.has(id)) return BOX_W;
    stack.add(id);
    const ps = parentsOf(id);
    let w = BOX_W;
    if (ps) {
      const ws = ps.map((p) => (p === null ? BOX_W : upWidth(p, stack)));
      w = Math.max(BOX_W, ws.reduce((a, b) => a + b, 0) + GAP_X * (ws.length - 1));
    }
    stack.delete(id);
    upCache.set(id, w);
    return w;
  }

  /**
   * Umístí předky osoby, jejíž box je na (x, y). `kids` jsou středy boxů,
   * ke kterým vedou spojnice od rodičů (osoba a případně její sourozenci).
   */
  function placeUp(id: number, x: number, y: number, node: NodeBox, stack: Set<number>, kids?: number[]) {
    const ps = parentsOf(id);
    if (!ps || stack.has(id)) return;
    stack.add(id);
    node.parentsShown = true;
    const centersOfKids = kids ?? [x + BOX_W / 2];
    const anchor = (Math.min(...centersOfKids) + Math.max(...centersOfKids)) / 2;
    const widths = ps.map((p) => (p === null ? BOX_W : upWidth(p, new Set())));
    const total = widths.reduce((a, b) => a + b, 0) + GAP_X * (widths.length - 1);
    let x0 = anchor - total / 2;
    const py = y - BOX_H - GAP_Y;
    const centers: number[] = [];
    ps.forEach((p, i) => {
      const bx = x0 + (widths[i] - BOX_W) / 2;
      x0 += widths[i] + GAP_X;
      centers.push(bx + BOX_W / 2);
      if (p === null) return;
      const n = addNode(p, bx, py, { ancestor: true });
      placeUp(p, bx, py, n, stack);
    });
    const midY = py + BOX_H / 2;
    const barY = y - GAP_Y / 2;
    const present = ps.map((p) => p !== null);
    let d = "";
    let from: number;
    let fromY: number;
    if (ps.length === 2 && present[0] && present[1]) {
      // spojnice rodičů (svazek), z jejího středu svislice dolů
      d += `M${centers[0] + BOX_W / 2},${midY} H${centers[1] - BOX_W / 2} `;
      from = (centers[0] + centers[1]) / 2;
      fromY = midY;
    } else {
      from = centers[present.indexOf(true)];
      fromY = py + BOX_H;
    }
    const left = Math.min(from, ...centersOfKids);
    const right = Math.max(from, ...centersOfKids);
    d += `M${from},${fromY} V${barY} M${left},${barY} H${right}`;
    for (const k of centersOfKids) d += ` M${k},${barY} V${y}`;
    edges.push({ key: `p${id}`, d });
    stack.delete(id);
  }

  // sourozenci v řádku s osobou (v pořadí z rodiny, tj. podle narození)
  const siblingIds = opt.siblings && opt.ancestors ? (parentFamily.get(g.root)?.children ?? []).filter((c) => people.has(c)) : [];
  let rootNode: NodeBox;
  if (siblingIds.length > 1) {
    let x = 0;
    const centers: number[] = [];
    let found: NodeBox | null = null;
    for (const c of siblingIds) {
      if (downSeen.has(c)) continue;
      const n = placeDown(c, x, 0, c === g.root);
      if (c === g.root) found = n;
      centers.push(n.x + BOX_W / 2);
      x += downWidth(c, new Set()) + GAP_X;
    }
    rootNode = found ?? placeDown(g.root, x, 0, true);
    placeUp(g.root, rootNode.x, rootNode.y, rootNode, new Set(), centers);
  } else {
    rootNode = placeDown(g.root, 0, 0, true);
    placeUp(g.root, rootNode.x, rootNode.y, rootNode, new Set());
  }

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

// ---- texty v boxech (strom na obrazovce i při exportu) ----

/** Roky narození a úmrtí do boxu. */
export function years(p: PersonRef): string {
  const y = (s: string | null) => (s ? (/\d{4}/.exec(s)?.[0] ?? s) : "");
  const b = y(p.birth);
  const d = y(p.death);
  if (!b && !d) return "";
  return d ? `${b ? "* " + b : ""} † ${d}`.trim() : `* ${b}`;
}

function cut(s: string, max: number): string {
  return s.length > max ? s.slice(0, max - 1) + "…" : s;
}

export function splitName(name: string, portrait: boolean): [string, string] {
  const max = portrait ? 15 : 20;
  const parts = (name || "(bez jména)").split(" ");
  if (parts.length < 2) return [cut(parts[0], max), ""];
  return [cut(parts.slice(0, -1).join(" "), max + 2), cut(parts[parts.length - 1], max)];
}

/** Sloučí dva výřezy rodokmenu (rozbalení větve za hranicí počtu generací). */
export function mergeGraphs(a: TreeGraph, b: TreeGraph): TreeGraph {
  const people = new Map(a.people.map((p) => [p.id, p]));
  for (const p of b.people) if (!people.has(p.id)) people.set(p.id, p);
  const families = new Map(a.families.map((f) => [f.id, { ...f, children: [...f.children] }]));
  for (const f of b.families) {
    const have = families.get(f.id);
    if (!have) families.set(f.id, { ...f, children: [...f.children] });
    else if (have.children.every((c) => f.children.includes(c))) have.children = [...f.children];
    else for (const c of f.children) if (!have.children.includes(c)) have.children.push(c);
  }
  return {
    root: a.root,
    people: [...people.values()],
    families: [...families.values()],
    more_ancestors: [...new Set([...a.more_ancestors, ...b.more_ancestors])],
    more_descendants: [...new Set([...a.more_descendants, ...b.more_descendants])],
  };
}

// Barevné zvýraznění příbuzných vybrané osoby v seznamu osob (jako v Ancestry 1).
// Barvy a zapnutí se pamatují v nastavení okna.
import type { PersonCard } from "$lib/types";

export type KinKind = "parent" | "partner" | "sibling" | "child";

export const KIN_LABELS: Record<KinKind, string> = {
  parent: "rodiče",
  partner: "partneři",
  sibling: "sourozenci",
  child: "děti",
};

const SINGULAR: Record<KinKind, string> = {
  parent: "rodič",
  partner: "partner",
  sibling: "sourozenec",
  child: "dítě",
};

const DEFAULTS: Record<KinKind, string> = {
  parent: "#e8a33d",
  partner: "#d0508a",
  sibling: "#3b9c6a",
  child: "#4a7fd8",
};

const saved = (() => {
  try {
    return JSON.parse(localStorage.getItem("kinHighlight") ?? "{}");
  } catch {
    return {};
  }
})();

export const kinHighlight = $state({
  on: (saved.on ?? true) as boolean,
  colors: { ...DEFAULTS, ...(saved.colors ?? {}) } as Record<KinKind, string>,
});

export function saveKinHighlight() {
  localStorage.setItem("kinHighlight", JSON.stringify(kinHighlight));
}

export function resetKinColors() {
  kinHighlight.colors = { ...DEFAULTS };
  saveKinHighlight();
}

/** Příbuzní z karty osoby: kdo je čím. */
export function kinOf(card: PersonCard | null): Map<number, KinKind> {
  const map = new Map<number, KinKind>();
  if (!card) return map;
  for (const u of card.unions) {
    for (const c of u.children) map.set(c.id, "child");
    if (u.partner) map.set(u.partner.id, "partner");
  }
  for (const f of card.parents) {
    for (const s of [...f.siblings, ...f.paternal_half_siblings, ...f.maternal_half_siblings]) map.set(s.id, "sibling");
    if (f.father) map.set(f.father.id, "parent");
    if (f.mother) map.set(f.mother.id, "parent");
  }
  map.delete(card.person.id);
  return map;
}

/** Styl položky seznamu pro příbuzného (proužek vlevo a jemný podklad). */
export function kinStyle(kin: Map<number, KinKind>, id: number): string | undefined {
  const k = kinHighlight.on ? kin.get(id) : undefined;
  if (!k) return undefined;
  const c = kinHighlight.colors[k];
  return `box-shadow: inset 0.25rem 0 0 ${c}; background: color-mix(in srgb, ${c} 14%, transparent);`;
}

export function kinTitle(kin: Map<number, KinKind>, id: number): string | undefined {
  const k = kinHighlight.on ? kin.get(id) : undefined;
  return k ? SINGULAR[k] : undefined;
}

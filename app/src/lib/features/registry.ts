// Seznam funkcí: každá složka `features/<název>/index.ts` exportuje `feature`.
// Nová funkce se tedy přidá jen novou složkou, bez úprav sdílených souborů.
// Složka může místo `feature` (nebo vedle něj) exportovat `background`: neviditelnou
// součást, která běží stále (posluchače událostí, klávesové zkratky).
import type { Component } from "svelte";
import type { AppApi, BackgroundProps, Feature, FeatureMenu } from "./types";

const modules = import.meta.glob<{
  feature?: Feature;
  /** Další položky nabídek téže funkce. */
  moreFeatures?: Feature[];
  background?: Component<BackgroundProps>;
}>(
  "./*/index.ts",
  { eager: true },
);

export const features: Feature[] = Object.values(modules)
  .flatMap((m) => [...(m.feature ? [m.feature] : []), ...(m.moreFeatures ?? [])])
  .sort((a, b) => (a.order ?? 100) - (b.order ?? 100) || a.label.localeCompare(b.label, "cs"));

export function featuresIn(menu: FeatureMenu, hasTree: boolean): Feature[] {
  return features.filter((f) => f.menu === menu && (hasTree || f.needsTree === false));
}

/** Po otevření rodokmenu: první funkce, která se chce ukázat (vrátí true), se otevře. */
export async function featureAfterOpen(app: AppApi): Promise<Feature | null> {
  for (const f of features) {
    try {
      if (await f.onTreeOpened?.(app)) return f;
    } catch {
      // chyba funkce nesmí zabránit otevření rodokmenu
    }
  }
  return null;
}

/** Součásti funkcí, které běží stále na pozadí hlavního okna. */
export const backgrounds: Component<BackgroundProps>[] = Object.values(modules).flatMap((m) =>
  m.background ? [m.background] : [],
);

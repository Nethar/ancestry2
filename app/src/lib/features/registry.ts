// Seznam funkcí: každá složka `features/<název>/index.ts` exportuje `feature`.
// Nová funkce se tedy přidá jen novou složkou, bez úprav sdílených souborů.
import type { AppApi, Feature, FeatureMenu } from "./types";

const modules = import.meta.glob<{ feature: Feature }>("./*/index.ts", { eager: true });

export const features: Feature[] = Object.values(modules)
  .map((m) => m.feature)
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

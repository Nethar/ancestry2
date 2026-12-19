// Jednorázové tipy v okně: bublina se ukáže při prvním otevření místa, kterého se týká,
// a po zavření už ne. V Nápovědě › Tip dne jde tipy zase zapnout.
import { invoke } from "@tauri-apps/api/core";

const SEEN_KEY = "atavia.tips.seen";

function load(): string[] {
  try {
    const v = JSON.parse(localStorage.getItem(SEEN_KEY) ?? "[]");
    return Array.isArray(v) ? v.filter((x) => typeof x === "string") : [];
  } catch {
    return [];
  }
}

export const tipState = $state<{ seen: string[]; automated: boolean }>({ seen: load(), automated: true });

// Testy ovládání tipy nevidí (bubliny by překážely), leda si je zapnou přes window.__ataviaTips.
invoke<boolean>("automated_test")
  .then((a) => (tipState.automated = a))
  .catch(() => (tipState.automated = false));
(window as unknown as { __ataviaTips: object }).__ataviaTips = {
  enable: () => (tipState.automated = false),
  reset: () => resetTips(),
};

export function tipVisible(id: string): boolean {
  return !tipState.automated && !tipState.seen.includes(id);
}

export function dismissTip(id: string) {
  if (tipState.seen.includes(id)) return;
  tipState.seen = [...tipState.seen, id];
  localStorage.setItem(SEEN_KEY, JSON.stringify(tipState.seen));
}

/** Zapne znovu všechny tipy (Nápověda › Tip dne). */
export function resetTips() {
  tipState.seen = [];
  localStorage.removeItem(SEEN_KEY);
}

export function anyTipSeen(): boolean {
  return tipState.seen.length > 0;
}

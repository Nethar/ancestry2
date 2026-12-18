// Mazání se neptá „Opravdu?“: smaže se hned a dole v okně se na chvíli ukáže
// „Smazáno: … Zpět“. Krok jde vrátit i později tlačítkem Zpět nebo v Historii změn.
// Potvrzení zůstává jen tam, kde Zpět nepomůže (např. rozdělení rodokmenu do nového souboru).
import { t } from "./i18n";
import type { Edited } from "./types";

export const deletedNotice = $state<{ text: string; step: string | null; n: number }>({ text: "", step: null, n: 0 });

/** Oznámí smazání; `edited` je výsledek mazání z jádra (podle něj se pozná, že Zpět vrátí právě tohle). */
export function announceDeleted(what: string, edited: Pick<Edited<unknown>, "history">, sentence = false) {
  deletedNotice.text = sentence ? what : t().common.deleted(what);
  deletedNotice.step = edited.history.undo;
  deletedNotice.n++;
}

// Dočasný most pro přejmenování programu (Ancestry 2 → Atavia 2).
// Verze s identifikátorem cz.nethar.ancestry ukládá nastavení z localStorage do souboru,
// který si po změně identifikátoru načte nová verze (cz.nethar.atavia).
// Až všichni uživatelé přejdou na novou verzi, tento soubor se smaže.
import { invoke } from "@tauri-apps/api/core";

let timer: ReturnType<typeof setTimeout> | undefined;

function dump() {
  timer = undefined;
  const all: Record<string, string> = {};
  for (let i = 0; i < localStorage.length; i++) {
    const key = localStorage.key(i);
    if (key !== null) all[key] = localStorage.getItem(key) ?? "";
  }
  invoke("rename_bridge_save", { json: JSON.stringify(all) }).catch(() => {});
}

function schedule() {
  if (timer === undefined) timer = setTimeout(dump, 2000);
}

if (typeof window !== "undefined" && "__TAURI_INTERNALS__" in window) {
  const proto = Storage.prototype;
  const setItem = proto.setItem;
  const removeItem = proto.removeItem;
  proto.setItem = function (key: string, value: string) {
    setItem.call(this, key, value);
    if (this === localStorage) schedule();
  };
  proto.removeItem = function (key: string) {
    removeItem.call(this, key);
    if (this === localStorage) schedule();
  };
  schedule();
}

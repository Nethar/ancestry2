// Texty okna „Heslo k rodokmenu“ (čeština je zdroj, ostatní jazyky viz CLAUDE.md, Překlady).
import { localized } from "$lib/i18n";

export const tx = localized({
  cs: {
    menu: "Heslo k rodokmenu…",
    menuTitle: "Ochrana rodokmenu heslem: nastavení, změna nebo zrušení hesla",
    title: "Heslo k rodokmenu",
    intro:
      "Rodokmen chráněný heslem je v souboru celý zašifrovaný, včetně fotek a dokumentů. " +
      "Bez hesla ho nikdo neotevře. Zašifrované jsou i jeho automatické zálohy.",
    warning:
      "Zapomenuté heslo nejde nijak obnovit, ani autorem programu. Bez hesla se k rodokmenu " +
      "už nedostanete. Heslo si proto bezpečně poznamenejte.",
    protectedNow: "Rodokmen je chráněný heslem.",
    unprotectedNow: "Rodokmen zatím heslem chráněný není.",
    unsavedNote: "Rodokmen ještě není uložený; heslo se použije při uložení (Uložit jako).",
    current: "Současné heslo",
    newPassword: "Nové heslo",
    repeat: "Nové heslo znovu",
    set: "Nastavit heslo",
    change: "Změnit heslo",
    remove: "Zrušit heslo",
    close: "Zavřít",
    cancel: "Zrušit",
    mismatch: "Hesla se neshodují.",
    empty: "Zadejte nové heslo.",
    short: "Heslo je velmi krátké. Doporučujeme aspoň 8 znaků.",
    wrongCurrent: "Současné heslo není správné.",
    doneSet: "Rodokmen je teď chráněný heslem.",
    doneChanged: "Heslo k rodokmenu je změněné.",
    doneRemoved: "Heslo k rodokmenu je zrušené.",
    confirmRemove:
      "Opravdu zrušit heslo? Rodokmen i jeho zálohy pak bude moci otevřít kdokoli, kdo má soubor.",
  },
});

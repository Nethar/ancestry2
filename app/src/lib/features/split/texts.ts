// Texty okna Nový rodokmen z vybraných osob.
import { localized } from "$lib/i18n";

export const tx = localized({
  cs: {
    menu: "Nový rodokmen z vybraných osob…",
    menuTitle: "Oddělit část rodokmenu do nového souboru",
    title: "Nový rodokmen z vybraných osob",
    done: "Nový rodokmen z vybraných osob. Uložte ho tlačítkem „Uložit…“.",
    /** saved: otevřený rodokmen je uložený v souboru. */
    intro: (saved: boolean) =>
      "Vyberte osoby, které má nový rodokmen obsahovat. Přenesou se s fotkami, dokumenty a skupinami; " +
      `vazby na nevybrané osoby se vynechají. Otevřený rodokmen zůstane beze změny${saved ? " ve svém souboru" : ""}.`,
    create: (n: number) => `Vytvořit nový rodokmen (${n})`,
    unsavedQuestion: "Otevřený rodokmen není uložený a jeho změny se ztratí. Pokračovat?",
    continue: "Pokračovat",
  },
  sk: {
    menu: "Nový rodokmeň z vybraných osôb…",
    menuTitle: "Oddeliť časť rodokmeňa do nového súboru",
    title: "Nový rodokmeň z vybraných osôb",
    done: "Nový rodokmeň z vybraných osôb. Uložte ho tlačidlom „Uložiť…“.",
    intro: (saved: boolean) =>
      "Vyberte osoby, ktoré má nový rodokmeň obsahovať. Prenesú sa s fotkami, dokumentmi a skupinami; " +
      `väzby na nevybrané osoby sa vynechajú. Otvorený rodokmeň zostane bez zmeny${saved ? " vo svojom súbore" : ""}.`,
    create: (n: number) => `Vytvoriť nový rodokmeň (${n})`,
    unsavedQuestion: "Otvorený rodokmeň nie je uložený a jeho zmeny sa stratia. Pokračovať?",
    continue: "Pokračovať",
  },
  en: {
    menu: "New tree from selected people…",
    menuTitle: "Split part of the family tree into a new file",
    title: "New tree from selected people",
    done: "New family tree from the selected people. Save it with “Save…”.",
    intro: (saved: boolean) =>
      "Choose the people the new family tree should contain. Their photos, documents and groups come with them; " +
      `links to people you did not choose are left out. The open family tree stays unchanged${saved ? " in its file" : ""}.`,
    create: (n: number) => `Create new tree (${n})`,
    unsavedQuestion: "The open family tree is not saved and its changes will be lost. Continue?",
    continue: "Continue",
  },
});

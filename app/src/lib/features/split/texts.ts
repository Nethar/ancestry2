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
});

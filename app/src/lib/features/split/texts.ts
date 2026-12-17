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
  de: {
    menu: "Neuer Stammbaum aus ausgewählten Personen…",
    menuTitle: "Einen Teil des Stammbaums in eine neue Datei auslagern",
    title: "Neuer Stammbaum aus ausgewählten Personen",
    done: "Neuer Stammbaum aus den ausgewählten Personen. Speichern Sie ihn mit „Speichern…“.",
    intro: (saved) =>
      "Wählen Sie die Personen, die der neue Stammbaum enthalten soll. Sie werden mit Fotos, Dokumenten und Gruppen übernommen; " +
      `Verbindungen zu nicht ausgewählten Personen entfallen. Der geöffnete Stammbaum bleibt${saved ? " in seiner Datei" : ""} unverändert.`,
    create: (n) => `Neuen Stammbaum anlegen (${n})`,
    unsavedQuestion: "Der geöffnete Stammbaum ist nicht gespeichert, seine Änderungen gehen verloren. Fortfahren?",
    continue: "Fortfahren",
  },
  fr: {
    menu: "Nouvel arbre à partir des personnes choisies…",
    menuTitle: "Extraire une partie de l’arbre dans un nouveau fichier",
    title: "Nouvel arbre à partir des personnes choisies",
    done: "Nouvel arbre créé à partir des personnes choisies. Enregistrez-le avec « Enregistrer… ».",
    intro: (saved) =>
      "Choisissez les personnes que le nouvel arbre doit contenir. Elles sont reprises avec leurs photos, documents et groupes ; " +
      `les liens vers les personnes non choisies sont omis. L’arbre ouvert reste inchangé${saved ? " dans son fichier" : ""}.`,
    create: (n) => `Créer le nouvel arbre (${n})`,
    unsavedQuestion: "L’arbre ouvert n’est pas enregistré et ses modifications seront perdues. Continuer ?",
    continue: "Continuer",
  },
  pl: {
    menu: "Nowe drzewo z zaznaczonych osób…",
    menuTitle: "Wydziel część drzewa do nowego pliku",
    title: "Nowe drzewo z zaznaczonych osób",
    done: "Nowe drzewo z zaznaczonych osób. Zapisz je przyciskiem „Zapisz…”.",
    intro: (saved) =>
      "Zaznacz osoby, które ma zawierać nowe drzewo. Zostaną przeniesione ze zdjęciami, dokumentami i grupami; " +
      `powiązania z niezaznaczonymi osobami zostaną pominięte. Otwarte drzewo pozostanie bez zmian${saved ? " w swoim pliku" : ""}.`,
    create: (n) => `Utwórz nowe drzewo (${n})`,
    unsavedQuestion: "Otwarte drzewo nie jest zapisane i jego zmiany zostaną utracone. Kontynuować?",
    continue: "Kontynuuj",
  },
  pt: {
    menu: "Nova árvore com as pessoas selecionadas…",
    menuTitle: "Separar parte da árvore num novo ficheiro",
    title: "Nova árvore com as pessoas selecionadas",
    done: "Nova árvore com as pessoas selecionadas. Guarde-a com o botão «Guardar…».",
    intro: (saved) =>
      "Selecione as pessoas que a nova árvore deve conter. São copiadas com as fotografias, documentos e grupos; " +
      `as ligações a pessoas não selecionadas são omitidas. A árvore aberta fica inalterada${saved ? " no seu ficheiro" : ""}.`,
    create: (n) => `Criar nova árvore (${n})`,
    unsavedQuestion: "A árvore aberta não está guardada e as alterações perder-se-ão. Continuar?",
    continue: "Continuar",
  },
});

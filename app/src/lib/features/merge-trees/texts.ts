// Texty spojení dvou rodokmenů.
import { localized, pluralCs } from "$lib/i18n";

export const tx = localized({
  cs: {
    menu: "Spojit s jiným rodokmenem…",
    menuTitle: "Připojí osoby, svazky, fotky a soubory z jiného rodokmenu; shodné osoby se spojí",
    title: "Spojit s jiným rodokmenem",
    titleWith: (name: string) => `Spojit s rodokmenem ${name}`,
    /** Filtr v dialogu výběru souboru. */
    fileFilter: "Rodokmeny Ancestry",
    wrongPassword: "Heslo nesouhlasí.",
    /** Důvod shody, když ji uživatel určil sám. */
    manual: "označeno ručně",
    done: (merged: number, added: number, families: number, media: number, same: number) =>
      `Spojeno: ${merged} ${pluralCs(merged, "shodná osoba", "shodné osoby", "shodných osob")}, ` +
      `${added} ${pluralCs(added, "nová", "nové", "nových")}, ` +
      `${families} ${pluralCs(families, "svazek", "svazky", "svazků")}, ` +
      `${media} ${pluralCs(media, "nový soubor", "nové soubory", "nových souborů")}` +
      (same ? ` (${same} ${pluralCs(same, "stejný se nezdvojil", "stejné se nezdvojily", "stejných se nezdvojilo")})` : "") +
      ". Celé spojení jde vrátit tlačítkem Zpět.",
    intro:
      "Osoby, svazky, fotky a soubory z jiného rodokmenu se připojí k tomuto. Shodné osoby program " +
      "rozpozná sám, můžete je ale opravit. Kde se údaje liší, vyberete správný. Druhý rodokmen se nezmění " +
      "a celé spojení jde vrátit tlačítkem Zpět.",
    sameIdent: "Osoby se stejným ID považovat za shodné, když souhlasí aspoň jméno nebo příjmení",
    passwordProtected: "Rodokmen je chráněný heslem:",
    open: "Otevřít",
    summary: (name: string, persons: number, families: number, media: number) =>
      `V rodokmenu ${name} je ${persons} ${pluralCs(persons, "osoba", "osoby", "osob")}, ` +
      `${families} ${pluralCs(families, "svazek", "svazky", "svazků")} a ` +
      `${media} ${pluralCs(media, "fotka nebo soubor", "fotky a soubory", "fotek a souborů")}.`,
    /** Následuje tučné číslo. */
    willMerge: (n: number) => ` ${pluralCs(n, "osoba se spojí se shodnou", "osoby se spojí se shodnými", "osob se spojí se shodnými")}, `,
    willAdd: (n: number) => ` ${pluralCs(n, "přibude", "přibudou", "přibude")}.`,
    tabAll: (n: number) => `Všechny (${n})`,
    tabMatched: (n: number) => `Spojované (${n})`,
    tabSingle: (n: number) => `Samostatné (${n})`,
    search: "Hledat…",
    rematchTitle: "Znovu rozpoznat shodné osoby",
    rematch: "shoda podle ID",
    otherColumn: (name: string) => `Osoba v rodokmenu ${name}`,
    thisColumn: "Shodná osoba v tomto rodokmenu",
    parents: (names: string) => `rodiče ${names}`,
    id: (ident: string) => `ID ${ident}`,
    newPerson: "přibude jako nová osoba",
    notSameTitle: "Nejde o stejnou osobu",
    notSame: "Jiná osoba",
    change: "Změnit…",
    sameAs: "Shodná s…",
    nobody: "Nikdo nevyhovuje.",
    noConflicts: "U shodných osob se žádné údaje neliší. Chybějící údaje se doplní z druhého rodokmenu.",
    conflictsIntro: "Tyto údaje se u shodných osob liší. Vyberte správné; chybějící údaje se doplní samy.",
    allThis: "vše z tohoto",
    allOther: (name: string) => `vše z rodokmenu ${name}`,
    portraitThis: "Portrét v tomto rodokmenu",
    portraitOther: "Portrét v druhém rodokmenu",
    /** Volba hodnoty z tohoto (otevřeného) rodokmenu. */
    thisTree: "tento",
    image: "(obrázek)",
    otherTree: "Jiný rodokmen",
    backToPersons: "← Shodné osoby",
    loading: "Načítám…",
    pick: "Vybrat rodokmen…",
    next: "Pokračovat",
    merging: "Spojuji…",
    merge: "Spojit rodokmeny",
    sameFor: (name: string) => `Shodná osoba pro ${name}`,
    markSame: "Označit jako shodnou",
  },
  sk: {
    menu: "Spojiť s iným rodokmeňom…",
    menuTitle: "Pripojí osoby, zväzky, fotky a súbory z iného rodokmeňa; zhodné osoby sa spoja",
    title: "Spojiť s iným rodokmeňom",
    titleWith: (name: string) => `Spojiť s rodokmeňom ${name}`,
    fileFilter: "Rodokmene Ancestry",
    wrongPassword: "Heslo nesúhlasí.",
    manual: "označené ručne",
    done: (merged: number, added: number, families: number, media: number, same: number) =>
      `Spojené: ${merged} ${pluralCs(merged, "zhodná osoba", "zhodné osoby", "zhodných osôb")}, ` +
      `${added} ${pluralCs(added, "nová", "nové", "nových")}, ` +
      `${families} ${pluralCs(families, "zväzok", "zväzky", "zväzkov")}, ` +
      `${media} ${pluralCs(media, "nový súbor", "nové súbory", "nových súborov")}` +
      (same ? ` (${same} ${pluralCs(same, "rovnaký sa nezdvojil", "rovnaké sa nezdvojili", "rovnakých sa nezdvojilo")})` : "") +
      ". Celé spojenie sa dá vrátiť tlačidlom Späť.",
    intro:
      "Osoby, zväzky, fotky a súbory z iného rodokmeňa sa pripoja k tomuto. Zhodné osoby program " +
      "rozpozná sám, môžete ich však opraviť. Kde sa údaje líšia, vyberiete správny. Druhý rodokmeň sa nezmení " +
      "a celé spojenie sa dá vrátiť tlačidlom Späť.",
    sameIdent: "Osoby s rovnakým ID považovať za zhodné, keď súhlasí aspoň meno alebo priezvisko",
    passwordProtected: "Rodokmeň je chránený heslom:",
    open: "Otvoriť",
    summary: (name: string, persons: number, families: number, media: number) =>
      `V rodokmeni ${name} je ${persons} ${pluralCs(persons, "osoba", "osoby", "osôb")}, ` +
      `${families} ${pluralCs(families, "zväzok", "zväzky", "zväzkov")} a ` +
      `${media} ${pluralCs(media, "fotka alebo súbor", "fotky a súbory", "fotiek a súborov")}.`,
    willMerge: (n: number) => ` ${pluralCs(n, "osoba sa spojí so zhodnou", "osoby sa spoja so zhodnými", "osôb sa spojí so zhodnými")}, `,
    willAdd: (n: number) => ` ${pluralCs(n, "pribudne", "pribudnú", "pribudne")}.`,
    tabAll: (n: number) => `Všetky (${n})`,
    tabMatched: (n: number) => `Spájané (${n})`,
    tabSingle: (n: number) => `Samostatné (${n})`,
    search: "Hľadať…",
    rematchTitle: "Znova rozpoznať zhodné osoby",
    rematch: "zhoda podľa ID",
    otherColumn: (name: string) => `Osoba v rodokmeni ${name}`,
    thisColumn: "Zhodná osoba v tomto rodokmeni",
    parents: (names: string) => `rodičia ${names}`,
    id: (ident: string) => `ID ${ident}`,
    newPerson: "pribudne ako nová osoba",
    notSameTitle: "Nejde o tú istú osobu",
    notSame: "Iná osoba",
    change: "Zmeniť…",
    sameAs: "Zhodná s…",
    nobody: "Nikto nevyhovuje.",
    noConflicts: "Pri zhodných osobách sa žiadne údaje nelíšia. Chýbajúce údaje sa doplnia z druhého rodokmeňa.",
    conflictsIntro: "Tieto údaje sa pri zhodných osobách líšia. Vyberte správne; chýbajúce údaje sa doplnia samy.",
    allThis: "všetko z tohto",
    allOther: (name: string) => `všetko z rodokmeňa ${name}`,
    portraitThis: "Portrét v tomto rodokmeni",
    portraitOther: "Portrét v druhom rodokmeni",
    thisTree: "tento",
    image: "(obrázok)",
    otherTree: "Iný rodokmeň",
    backToPersons: "← Zhodné osoby",
    loading: "Načítavam…",
    pick: "Vybrať rodokmeň…",
    next: "Pokračovať",
    merging: "Spájam…",
    merge: "Spojiť rodokmene",
    sameFor: (name: string) => `Zhodná osoba pre ${name}`,
    markSame: "Označiť ako zhodnú",
  },
  en: {
    menu: "Merge with another family tree…",
    menuTitle: "Adds people, unions, photos and files from another family tree; matching people are merged",
    title: "Merge with another family tree",
    titleWith: (name: string) => `Merge with family tree ${name}`,
    fileFilter: "Ancestry family trees",
    wrongPassword: "Incorrect password.",
    manual: "matched by hand",
    done: (merged: number, added: number, families: number, media: number, same: number) =>
      `Merged: ${merged} matching ${merged === 1 ? "person" : "people"}, ` +
      `${added} new, ` +
      `${families} ${families === 1 ? "union" : "unions"}, ` +
      `${media} new ${media === 1 ? "file" : "files"}` +
      (same ? ` (${same} identical ${same === 1 ? "file was" : "files were"} not duplicated)` : "") +
      ". You can undo the whole merge with Undo.",
    intro:
      "People, unions, photos and files from the other family tree are added to this one. The program " +
      "finds matching people itself, but you can correct the matches. Where details differ, you choose the right one. " +
      "The other family tree is not changed and you can undo the whole merge with Undo.",
    sameIdent: "Treat people with the same ID as matching if at least the given name or surname agrees",
    passwordProtected: "The family tree is password-protected:",
    open: "Open",
    summary: (name: string, persons: number, families: number, media: number) =>
      `Family tree ${name} contains ${persons} ${persons === 1 ? "person" : "people"}, ` +
      `${families} ${families === 1 ? "union" : "unions"} and ` +
      `${media} ${media === 1 ? "photo or file" : "photos and files"}.`,
    willMerge: (n: number) => ` ${n === 1 ? "person will be merged with a match" : "people will be merged with their matches"}, `,
    willAdd: (_n: number) => " will be added.",
    tabAll: (n: number) => `All (${n})`,
    tabMatched: (n: number) => `Matched (${n})`,
    tabSingle: (n: number) => `Unmatched (${n})`,
    search: "Search…",
    rematchTitle: "Find matching people again",
    rematch: "match by ID",
    otherColumn: (name: string) => `Person in family tree ${name}`,
    thisColumn: "Matching person in this family tree",
    parents: (names: string) => `parents ${names}`,
    id: (ident: string) => `ID ${ident}`,
    newPerson: "will be added as a new person",
    notSameTitle: "Not the same person",
    notSame: "Different person",
    change: "Change…",
    sameAs: "Same as…",
    nobody: "No one matches.",
    noConflicts: "No details differ between the matching people. Missing details will be filled in from the other family tree.",
    conflictsIntro: "These details differ between the matching people. Choose the correct ones; missing details are filled in automatically.",
    allThis: "all from this one",
    allOther: (name: string) => `all from ${name}`,
    portraitThis: "Portrait in this family tree",
    portraitOther: "Portrait in the other family tree",
    thisTree: "this one",
    image: "(image)",
    otherTree: "Other family tree",
    backToPersons: "← Matching people",
    loading: "Loading…",
    pick: "Choose family tree…",
    next: "Continue",
    merging: "Merging…",
    merge: "Merge family trees",
    sameFor: (name: string) => `Matching person for ${name}`,
    markSame: "Mark as matching",
  },
  de: {
    menu: "Mit anderem Stammbaum zusammenführen…",
    menuTitle: "Übernimmt Personen, Verbindungen, Fotos und Dateien aus einem anderen Stammbaum; gleiche Personen werden zusammengeführt",
    title: "Mit anderem Stammbaum zusammenführen",
    titleWith: (name) => `Mit dem Stammbaum ${name} zusammenführen`,
    fileFilter: "Ancestry-Stammbäume",
    wrongPassword: "Das Passwort stimmt nicht.",
    manual: "von Hand zugeordnet",
    done: (merged, added, families, media, same) =>
      `Zusammengeführt: ${merged} gleiche ${merged === 1 ? "Person" : "Personen"}, ${added} neu, ` +
      `${families} ${families === 1 ? "Verbindung" : "Verbindungen"}, ${media} neue ${media === 1 ? "Datei" : "Dateien"}` +
      (same ? ` (${same} gleiche nicht doppelt übernommen)` : "") +
      ". Die ganze Zusammenführung lässt sich mit „Rückgängig“ zurücknehmen.",
    intro:
      "Personen, Verbindungen, Fotos und Dateien aus einem anderen Stammbaum werden in diesen übernommen. Gleiche Personen erkennt " +
      "das Programm selbst, Sie können die Zuordnung aber korrigieren. Wo sich Angaben unterscheiden, wählen Sie die richtige. Der andere Stammbaum " +
      "bleibt unverändert, und die ganze Zusammenführung lässt sich mit „Rückgängig“ zurücknehmen.",
    sameIdent: "Personen mit gleicher ID als gleich ansehen, wenn mindestens Vor- oder Nachname übereinstimmt",
    passwordProtected: "Der Stammbaum ist durch ein Passwort geschützt:",
    open: "Öffnen",
    summary: (name, persons, families, media) =>
      `Der Stammbaum ${name} enthält ${persons} ${persons === 1 ? "Person" : "Personen"}, ` +
      `${families} ${families === 1 ? "Verbindung" : "Verbindungen"} und ${media} Fotos und Dateien.`,
    willMerge: (n) => ` ${n === 1 ? "Person wird" : "Personen werden"} mit gleichen zusammengeführt, `,
    willAdd: (n) => ` ${n === 1 ? "kommt" : "kommen"} neu hinzu.`,
    tabAll: (n) => `Alle (${n})`,
    tabMatched: (n) => `Zusammengeführt (${n})`,
    tabSingle: (n) => `Eigenständig (${n})`,
    search: "Suchen…",
    rematchTitle: "Gleiche Personen neu erkennen",
    rematch: "Zuordnung nach ID",
    otherColumn: (name) => `Person im Stammbaum ${name}`,
    thisColumn: "Gleiche Person in diesem Stammbaum",
    parents: (names) => `Eltern ${names}`,
    id: (ident) => `ID ${ident}`,
    newPerson: "kommt als neue Person hinzu",
    notSameTitle: "Es ist nicht dieselbe Person",
    notSame: "Andere Person",
    change: "Ändern…",
    sameAs: "Gleich mit…",
    nobody: "Niemand passt.",
    noConflicts: "Bei den gleichen Personen unterscheiden sich keine Angaben. Fehlende Angaben werden aus dem anderen Stammbaum ergänzt.",
    conflictsIntro: "Diese Angaben unterscheiden sich bei gleichen Personen. Wählen Sie die richtigen; fehlende Angaben werden automatisch ergänzt.",
    allThis: "alles aus diesem",
    allOther: (name) => `alles aus dem Stammbaum ${name}`,
    portraitThis: "Porträt in diesem Stammbaum",
    portraitOther: "Porträt im anderen Stammbaum",
    thisTree: "dieser",
    image: "(Bild)",
    otherTree: "Anderer Stammbaum",
    backToPersons: "← Gleiche Personen",
    loading: "Wird geladen…",
    pick: "Stammbaum wählen…",
    next: "Weiter",
    merging: "Wird zusammengeführt…",
    merge: "Stammbäume zusammenführen",
    sameFor: (name) => `Gleiche Person für ${name}`,
    markSame: "Als gleich markieren",
  },
  fr: {
    menu: "Fusionner avec un autre arbre…",
    menuTitle: "Ajoute les personnes, unions, photos et fichiers d’un autre arbre ; les personnes identiques sont fusionnées",
    title: "Fusionner avec un autre arbre",
    titleWith: (name) => `Fusionner avec l’arbre ${name}`,
    fileFilter: "Arbres Ancestry",
    wrongPassword: "Le mot de passe ne correspond pas.",
    manual: "associée manuellement",
    done: (merged, added, families, media, same) =>
      `Fusion terminée : ${merged} ${merged > 1 ? "personnes identiques" : "personne identique"}, ` +
      `${added} ${added > 1 ? "nouvelles" : "nouvelle"}, ${families} ${families > 1 ? "unions" : "union"}, ` +
      `${media} ${media > 1 ? "nouveaux fichiers" : "nouveau fichier"}` +
      (same ? ` (${same} en double non repris)` : "") +
      ". Toute la fusion peut être annulée avec le bouton Annuler.",
    intro:
      "Les personnes, unions, photos et fichiers d’un autre arbre sont ajoutés à celui-ci. Le programme reconnaît lui-même " +
      "les personnes identiques, mais vous pouvez corriger. Là où les informations diffèrent, vous choisissez la bonne. L’autre arbre " +
      "n’est pas modifié et toute la fusion peut être annulée avec le bouton Annuler.",
    sameIdent: "Considérer comme identiques les personnes de même numéro si au moins le prénom ou le nom concorde",
    passwordProtected: "L’arbre est protégé par un mot de passe :",
    open: "Ouvrir",
    summary: (name, persons, families, media) =>
      `L’arbre ${name} contient ${persons} ${persons > 1 ? "personnes" : "personne"}, ` +
      `${families} ${families > 1 ? "unions" : "union"} et ${media} photos et fichiers.`,
    willMerge: (n) => ` ${n > 1 ? "personnes seront fusionnées" : "personne sera fusionnée"} avec leur double, `,
    willAdd: (n) => ` ${n > 1 ? "seront ajoutées" : "sera ajoutée"}.`,
    tabAll: (n) => `Toutes (${n})`,
    tabMatched: (n) => `Fusionnées (${n})`,
    tabSingle: (n) => `Seules (${n})`,
    search: "Rechercher…",
    rematchTitle: "Reconnaître à nouveau les personnes identiques",
    rematch: "correspondance par numéro",
    otherColumn: (name) => `Personne dans l’arbre ${name}`,
    thisColumn: "Personne identique dans cet arbre",
    parents: (names) => `parents ${names}`,
    id: (ident) => `N° ${ident}`,
    newPerson: "sera ajoutée comme nouvelle personne",
    notSameTitle: "Ce n’est pas la même personne",
    notSame: "Autre personne",
    change: "Modifier…",
    sameAs: "Identique à…",
    nobody: "Aucune personne ne correspond.",
    noConflicts: "Aucune information ne diffère entre les personnes identiques. Les informations manquantes seront complétées à partir de l’autre arbre.",
    conflictsIntro: "Ces informations diffèrent entre les personnes identiques. Choisissez les bonnes ; les informations manquantes seront complétées automatiquement.",
    allThis: "tout de cet arbre",
    allOther: (name) => `tout de l’arbre ${name}`,
    portraitThis: "Portrait dans cet arbre",
    portraitOther: "Portrait dans l’autre arbre",
    thisTree: "cet arbre",
    image: "(image)",
    otherTree: "Autre arbre",
    backToPersons: "← Personnes identiques",
    loading: "Chargement…",
    pick: "Choisir l’arbre…",
    next: "Continuer",
    merging: "Fusion…",
    merge: "Fusionner les arbres",
    sameFor: (name) => `Personne identique à ${name}`,
    markSame: "Marquer comme identique",
  },
});

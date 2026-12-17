// Texty spojení dvou rodokmenů.
import { localized, pluralCs, pluralPl } from "$lib/i18n";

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
  pl: {
    menu: "Scal z innym drzewem…",
    menuTitle: "Dołącza osoby, związki, zdjęcia i pliki z innego drzewa; te same osoby zostaną scalone",
    title: "Scal z innym drzewem",
    titleWith: (name) => `Scal z drzewem ${name}`,
    fileFilter: "Drzewa genealogiczne Ancestry",
    wrongPassword: "Nieprawidłowe hasło.",
    manual: "oznaczono ręcznie",
    done: (merged, added, families, media, same) =>
      `Scalono: ${merged} ${pluralPl(merged, "ta sama osoba", "te same osoby", "tych samych osób")}, ` +
      `${added} ${pluralPl(added, "nowa", "nowe", "nowych")}, ` +
      `${families} ${pluralPl(families, "związek", "związki", "związków")}, ` +
      `${media} ${pluralPl(media, "nowy plik", "nowe pliki", "nowych plików")}` +
      (same ? ` (${same} ${pluralPl(same, "identyczny nie został zdublowany", "identyczne nie zostały zdublowane", "identycznych nie zostało zdublowanych")})` : "") +
      ". Całe scalenie można cofnąć przyciskiem Cofnij.",
    intro:
      "Osoby, związki, zdjęcia i pliki z innego drzewa zostaną dołączone do tego. Te same osoby program " +
      "rozpozna sam, ale możesz to poprawić. Tam, gdzie dane się różnią, wybierzesz właściwe. Drugie drzewo się nie zmieni, " +
      "a całe scalenie można cofnąć przyciskiem Cofnij.",
    sameIdent: "Osoby z tym samym ID uznawać za tę samą osobę, jeśli zgadza się przynajmniej imię lub nazwisko",
    passwordProtected: "Drzewo jest chronione hasłem:",
    open: "Otwórz",
    summary: (name, persons, families, media) =>
      `W drzewie ${name} jest ${persons} ${pluralPl(persons, "osoba", "osoby", "osób")}, ` +
      `${families} ${pluralPl(families, "związek", "związki", "związków")} i ` +
      `${media} ${pluralPl(media, "zdjęcie lub plik", "zdjęcia i pliki", "zdjęć i plików")}.`,
    willMerge: (n) => ` ${pluralPl(n, "osoba zostanie scalona z tą samą", "osoby zostaną scalone z tymi samymi", "osób zostanie scalonych z tymi samymi")}, `,
    willAdd: (n) => ` ${pluralPl(n, "przybędzie", "przybędą", "przybędzie")}.`,
    tabAll: (n) => `Wszystkie (${n})`,
    tabMatched: (n) => `Scalane (${n})`,
    tabSingle: (n) => `Osobne (${n})`,
    search: "Szukaj…",
    rematchTitle: "Ponownie rozpoznaj te same osoby",
    rematch: "zgodność według ID",
    otherColumn: (name) => `Osoba w drzewie ${name}`,
    thisColumn: "Ta sama osoba w tym drzewie",
    parents: (names) => `rodzice ${names}`,
    id: (ident) => `ID ${ident}`,
    newPerson: "przybędzie jako nowa osoba",
    notSameTitle: "To nie jest ta sama osoba",
    notSame: "Inna osoba",
    change: "Zmień…",
    sameAs: "Ta sama co…",
    nobody: "Nikt nie pasuje.",
    noConflicts: "U tych samych osób żadne dane się nie różnią. Brakujące dane zostaną uzupełnione z drugiego drzewa.",
    conflictsIntro: "Te dane różnią się u tych samych osób. Wybierz właściwe; brakujące dane uzupełnią się same.",
    allThis: "wszystko z tego",
    allOther: (name) => `wszystko z drzewa ${name}`,
    portraitThis: "Portret w tym drzewie",
    portraitOther: "Portret w drugim drzewie",
    thisTree: "to",
    image: "(obraz)",
    otherTree: "Inne drzewo",
    backToPersons: "← Te same osoby",
    loading: "Wczytywanie…",
    pick: "Wybierz drzewo…",
    next: "Dalej",
    merging: "Scalanie…",
    merge: "Scal drzewa",
    sameFor: (name) => `Ta sama osoba co ${name}`,
    markSame: "Oznacz jako tę samą",
  },
  pt: {
    menu: "Fundir com outra árvore…",
    menuTitle: "Junta pessoas, uniões, fotografias e ficheiros de outra árvore; as pessoas coincidentes são fundidas",
    title: "Fundir com outra árvore",
    titleWith: (name) => `Fundir com a árvore ${name}`,
    fileFilter: "Árvores genealógicas Ancestry",
    wrongPassword: "A palavra-passe está incorreta.",
    manual: "marcado manualmente",
    done: (merged, added, families, media, same) =>
      `Fusão concluída: ${merged} ${merged === 1 ? "pessoa coincidente" : "pessoas coincidentes"}, ` +
      `${added} ${added === 1 ? "nova" : "novas"}, ` +
      `${families} ${families === 1 ? "união" : "uniões"}, ` +
      `${media} ${media === 1 ? "ficheiro novo" : "ficheiros novos"}` +
      (same ? ` (${same} ${same === 1 ? "idêntico não foi duplicado" : "idênticos não foram duplicados"})` : "") +
      ". Toda a fusão pode ser anulada com o botão Anular.",
    intro:
      "As pessoas, uniões, fotografias e ficheiros de outra árvore são acrescentados a esta. O programa reconhece " +
      "sozinho as pessoas coincidentes, mas pode corrigi-lo. Onde os dados diferem, escolhe o correto. A outra árvore não é alterada " +
      "e toda a fusão pode ser anulada com o botão Anular.",
    sameIdent: "Considerar coincidentes as pessoas com o mesmo ID, se pelo menos o nome próprio ou o apelido coincidirem",
    passwordProtected: "A árvore está protegida por palavra-passe:",
    open: "Abrir",
    summary: (name, persons, families, media) =>
      `A árvore ${name} tem ${persons} ${persons === 1 ? "pessoa" : "pessoas"}, ` +
      `${families} ${families === 1 ? "união" : "uniões"} e ` +
      `${media} ${media === 1 ? "fotografia ou ficheiro" : "fotografias e ficheiros"}.`,
    willMerge: (n) => ` ${n === 1 ? "pessoa será fundida com a coincidente" : "pessoas serão fundidas com as coincidentes"}, `,
    willAdd: (n) => ` ${n === 1 ? "será acrescentada" : "serão acrescentadas"}.`,
    tabAll: (n) => `Todas (${n})`,
    tabMatched: (n) => `A fundir (${n})`,
    tabSingle: (n) => `Isoladas (${n})`,
    search: "Procurar…",
    rematchTitle: "Reconhecer de novo as pessoas coincidentes",
    rematch: "coincidência por ID",
    otherColumn: (name) => `Pessoa na árvore ${name}`,
    thisColumn: "Pessoa coincidente nesta árvore",
    parents: (names) => `pais: ${names}`,
    id: (ident) => `ID ${ident}`,
    newPerson: "será acrescentada como nova pessoa",
    notSameTitle: "Não é a mesma pessoa",
    notSame: "Outra pessoa",
    change: "Alterar…",
    sameAs: "Coincide com…",
    nobody: "Ninguém corresponde.",
    noConflicts: "Nas pessoas coincidentes nenhum dado difere. Os dados em falta são completados a partir da outra árvore.",
    conflictsIntro: "Estes dados diferem nas pessoas coincidentes. Escolha os corretos; os dados em falta são completados automaticamente.",
    allThis: "tudo desta",
    allOther: (name) => `tudo da árvore ${name}`,
    portraitThis: "Retrato nesta árvore",
    portraitOther: "Retrato na outra árvore",
    thisTree: "esta",
    image: "(imagem)",
    otherTree: "Outra árvore",
    backToPersons: "← Pessoas coincidentes",
    loading: "A carregar…",
    pick: "Escolher árvore…",
    next: "Continuar",
    merging: "A fundir…",
    merge: "Fundir árvores",
    sameFor: (name) => `Pessoa coincidente com ${name}`,
    markSame: "Marcar como coincidente",
  },
});

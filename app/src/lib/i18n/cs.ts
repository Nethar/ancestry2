// Čeština: zdrojový jazyk rozhraní. Ostatní jazyky (sk.ts, en.ts …) mají stejnou stavbu.
//
// Pokyny pro překladatele: nepřekládejte doslova, ale tak, jak by text zněl v rodopisném
// programu v daném jazyce. Komentáře u klíčů říkají, kde se text zobrazuje a co jsou parametry.
// Texty s parametry jsou funkce; množná čísla a rody si každý jazyk řeší ve své funkci.
import { pluralCs } from "./plural";

export const cs = {
  /** Obecná tlačítka a slova používaná v mnoha oknech. */
  common: {
    close: "Zavřít",
    cancel: "Zrušit",
    save: "Uložit",
    add: "Přidat",
    yes: "Ano",
    no: "Ne",
    /** Odkaz u chybové hlášky nahoře v okně. */
    dismiss: "zavřít",
    /** Osoba bez vyplněného jména (v seznamech a kartách). */
    noName: "(bez jména)",
  },

  /** Hlavní lišta okna. */
  toolbar: {
    /** Nový (prázdný) rodokmen. */
    newTree: "Nový",
    open: "Otevřít…",
    /** Nabídka s importy (GEDCOM, spojení rodokmenů …). */
    importMenu: "Import",
    exportMenu: "Export",
    toolsMenu: "Nástroje",
    /** Bublina tlačítka ↶; parametr je popis kroku, např. „úprava osoby Jan Novák“. */
    undoStep: (step: string) => `Zpět: ${step} (⌘Z)`,
    undo: "Zpět",
    redoStep: (step: string) => `Znovu: ${step} (⇧⌘Z)`,
    redo: "Znovu",
    /** Tlačítko: seznam všech kroků úprav s možností vrátit se o více kroků. */
    history: "Historie",
    historyTitle: "Historie změn: návrat o více kroků",
    /** Rychlé přidání osoby bez vazeb (muž / žena). */
    addMan: "+ Muž",
    addManTitle: "Přidat nového muže bez vazeb",
    addWoman: "+ Žena",
    addWomanTitle: "Přidat novou ženu bez vazeb",
    search: "Hledat",
    searchTitle: "Hledat osobu v seznamu (⌘F)",
    /** Procházení naposledy zobrazených osob (jako v prohlížeči). */
    backTitle: "Zpět (Alt+←)",
    forwardTitle: "Vpřed (Alt+→)",
    /** Štítek u názvu rodokmenu, který ještě není uložený v souboru. */
    unsaved: "neuloženo",
    /** Totéž u rodokmenu převedeného ze staré verze. */
    convertedUnsaved: "převedeno, neuloženo",
    saveAs: "Uložit…",
    saved: "✓ Uloženo",
    savedTitle: (path: string) => `Každá změna se hned ukládá do souboru ${path}`,
    /** Tlačítko se stránkou s údaji o rodokmenu. */
    treeInfo: "O rodokmenu",
    importWarnings: "Upozornění při převodu",
    settings: "Nastavení",
    /** Tlačítko pro instalaci nové verze programu. */
    updateTo: (version: string) => `Aktualizovat na ${version}`,
    downloading: "Stahuji…",
    downloadingPercent: (p: number) => `Stahuji… ${p} %`,
    installing: "Instaluji…",
    /** Malý text vpravo nahoře. */
    version: (v: string) => `verze ${v}`,
  },

  /** Hlášky hlavního okna. */
  app: {
    unsavedTitle: "Neuložené změny",
    unsavedQuestion: "Rodokmen ještě není uložený a změny by se ztratily. Pokračovat bez uložení?",
    discard: "Zahodit změny",
    backToTree: "Zpět k rodokmenu",
    /** Oznámení po Zpět / Znovu; parametr je popis kroku. */
    undone: (step: string) => `Vráceno: ${step}`,
    redone: (step: string) => `Znovu provedeno: ${step}`,
    savedAsView: "Strom je uložený jako zobrazení. Boxy teď můžete přesouvat.",
    savedNotice: "Uloženo. Každá další změna se do souboru uloží sama.",
    updateFailed: (e: string) => `Aktualizace se nepodařila: ${e}`,
    /** Filtry v dialogu pro otevření a uložení souboru. */
    filterTrees: "Rodokmeny Ancestry",
    filterAll: "Všechny soubory",
    filterAncestry2: "Rodokmen Ancestry 2",
    passwordProtected: "Rodokmen je chráněný heslem.",
    password: "Heslo",
    openButton: "Otevřít",
    wrongPassword: "Heslo není správné.",
    newPerson: "Nová osoba",
  },

  /** Seznam osob vlevo. */
  list: {
    searchPlaceholder: "Hledat osobu…",
    addPerson: "+ Osoba",
    addPersonTitle: "Přidat osobu bez vazeb",
    /** Počet zobrazených osob z celkového počtu, např. „12 z 340 osob“. */
    count: (shown: number, total: number) => `${shown} z ${total} osob`,
    sortTitle: "Řazení seznamu",
    sortName: "podle jména",
    sortBirth: "podle narození",
    sortId: "podle ID",
    sortFilled: "podle vyplnění",
    descending: "Sestupně",
    ascending: "Vzestupně",
    columnsTitle: "Zobrazované údaje",
    birthSurname: "rodné příjmení",
    id: "ID",
    filled: "% vyplněných údajů",
    /** Za jménem vdané ženy, např. „Nováková roz. Dvořáková“. */
    born: "roz.",
    filledTitle: (p: number) => `Vyplněno ${p} % důležitých údajů`,
    /** Popis táhla mezi seznamem a kartou (pro čtečky obrazovky). */
    widthLabel: "Šířka seznamu osob",
  },

  /** Záložky vpravo. */
  tabs: {
    card: "Karta osoby",
    tree: "Strom",
    views: "Zobrazení",
    viewsTitle: "Uložená zobrazení stromů: vlastní rozmístění, komentáře a barvy",
  },

  /** Stránka O rodokmenu. */
  info: {
    tree: "Rodokmen",
    people: "Osoby",
    families: "Rodiny",
    events: "Události",
    media: "Fotky, dokumenty a portréty",
    groups: "Skupiny",
    file: "Soubor",
    saveCopy: "Uložit kopii jako…",
    backups: "Zálohy…",
    historyDialog: "Historie změn…",
    fromGedcom: "Načteno z GEDCOM",
    fromLegacy: "Převod ze staré verze",
    /** „Formát GEDCOM 5.5.1, vytvořil program Gramps 5.2.“ */
    formatGedcom: (format: string, by: string | null) => `Formát ${format}${by ? `, vytvořil program ${by}` : ""}.`,
    /** „Formát rodz, uloženo verzí 1.0.21.“ (verze staré Ancestry) */
    formatLegacy: (format: string, by: string | null) => `Formát ${format}${by ? `, uloženo verzí ${by}` : ""}.`,
    saveHint: "Rodokmen uložte v novém formátu tlačítkem „Uložit…“. Původní soubor zůstane beze změny.",
    warnings: (n: number) => `Upozornění (${n})`,
    noWarnings: "Vše proběhlo bez upozornění.",
    noPeople: "Rodokmen zatím neobsahuje žádné osoby.",
    addFirst: "Přidat první osobu",
  },

  /** Úvodní obrazovka bez otevřeného rodokmenu. */
  start: {
    intro: "Otevřete rodokmen. Program umí i soubory ze staré verze Ancestry (.rodz, .rodx, .rod).",
    openTree: "Otevřít rodokmen…",
    recent: "Naposledy otevřené",
    forget: "Odebrat ze seznamu",
    openLast: "Po spuštění otevřít poslední rodokmen",
  },

  /** Okno Nastavení. */
  settings: {
    title: "Nastavení",
    language: "Jazyk",
    languageHint: "Jazyk oken a nabídek programu. Údaje v rodokmenu se nepřekládají.",
    snippetsTitle: "Vlastní texty na klávesách",
    snippetsHint: "Stiskem klávesy se text vloží do pole, ve kterém právě píšete. Hodí se pro často opakované údaje, třeba název farnosti nebo matriky.",
    notFilled: "nevyplněno",
  },

  /** Karta osoby (pravá část okna). */
  card: {
    deleteQuestion: (name: string) => `Opravdu smazat osobu ${name}? Krok jde vrátit tlačítkem Zpět.`,
    deleteTitle: "Smazat osobu",
    /** Tlačítko v potvrzení mazání. */
    deleteOk: "Smazat",
    /** Tlačítko v potvrzení mazání: osobu nemazat. */
    keep: "Ponechat",
    /** Druh dalšího jména osoby, píše se před jméno: „rozená Dvořáková“. */
    bornMale: "rozený",
    bornFemale: "rozená",
    marriedName: "po sňatku",
    nickname: "přezdívka",
    otherName: "jméno",
    /** Štítek u hlavní z více událostí stejného druhu (např. hlavní bydliště). */
    primary: "hlavní",
    addFather: "Přidat otce",
    addMother: "Přidat matku",
    /** Popisek pod osobou na kartě. */
    father: "otec",
    mother: "matka",
    unlinkFather: "Odpojit otce (osoba zůstane v rodokmenu)",
    unlinkMother: "Odpojit matku (osoba zůstane v rodokmenu)",
    siblings: "Sourozenci",
    unlinkSibling: "Odpojit sourozence z rodiny",
    /** Sourozenci se společným jen jedním rodičem. */
    halfSiblingsPaternal: "Nevlastní sourozenci po otci",
    halfSiblingsMaternal: "Nevlastní sourozenci po matce",
    addSibling: "Přidat sourozence",
    addHalfPaternal: "+ Nevlastní po otci",
    addHalfPaternalTitle: "Sourozenec, který má společného jen otce",
    addHalfPaternalDialog: "Přidat nevlastního sourozence po otci",
    addHalfMaternal: "+ Nevlastní po matce",
    addHalfMaternalTitle: "Sourozenec, který má společnou jen matku",
    addHalfMaternalDialog: "Přidat nevlastního sourozence po matce",
    portrait: "Portrét",
    /** Štítek u osoby, která žije. */
    living: "žije",
    /** Štítek u osoby uzamčené proti hromadným úpravám. */
    locked: "uzamčeno",
    edit: "Upravit",
    summary: "Shrnutí",
    summaryTitle: "Shrnutí osoby jako text k uložení nebo tisku",
    personSummary: "Shrnutí osoby",
    kin: "Příbuzní a vztahy",
    kinTitle: "Bratři, tety, bratranci, švagři… a vztah k jiné osobě",
    events: "Události",
    unions: "Partneři a děti",
    /** Malý odkaz u svazku. */
    editUnion: "upravit",
    unionSummary: "shrnutí",
    unionSummaryDialog: "Shrnutí svatby",
    /** Název souboru se shrnutím svatby. */
    unionFile: (a: string, b: string | null) => `${a} a ${b ?? "partner"}`,
    moveUp: "Posunout v pořadí partnerů nahoru",
    moveDown: "Posunout v pořadí partnerů dolů",
    unlinkPartner: "Odpojit partnera (osoba zůstane v rodokmenu)",
    unknownPartner: "Partner neznámý",
    children: (n: number) => (n ? `Děti (${n})` : "Děti"),
    unlinkChild: "Odpojit dítě z rodiny",
    addChildDialog: "Přidat dítě",
    /** Krátké tlačítko mezi dětmi. */
    addChildShort: "+ Dítě",
    addPartner: "Přidat partnera",
    addChild: "Přidat dítě",
    otherDetails: "Další údaje",
    writeEmail: "Napsat e-mail",
    call: "Zavolat",
    openBrowser: "Otevřít v prohlížeči",
    notes: "Poznámky",
    /** Název souboru s poznámkami. */
    notesFile: (name: string) => `${name} – poznámky`,
    /** Záznamy z matrik (citace zápisů). */
    registry: "Matriky",
    registryFile: (name: string) => `${name} – matriky`,
    /** Řádek dole na kartě; „změnit“ je odkaz pro změnu ID. */
    id: (id: string) => `ID ${id}`,
    changeId: "změnit",
    filled: (p: number) => `, vyplněno ${p} % důležitých údajů`,
    created: (date: string) => `Zapsáno ${date}.`,
    changed: (date: string) => `Naposledy změněno ${date}.`,
    editPerson: "Upravit osobu",
    sexLocked: "Pohlaví nejde změnit, osoba má partnera nebo děti. Nejdřív je odeberte.",
    deletePerson: "Smazat osobu",
    changeIdTitle: "Změna identifikátoru",
    idLabel: "Identifikátor (ID)",
    idHint: "Musí být v rodokmenu jedinečný. Prázdné pole vrátí výchozí číslo.",
  },

  /** Formulář osoby a svazku, přidání příbuzného. */
  editor: {
    sex: "Pohlaví",
    male: "muž",
    female: "žena",
    /** Pohlaví neznámé. */
    unknownSex: "neznámé",
    /** Zaškrtávátko: osoba žije. */
    living: "žijící",
    /** Zaškrtávátko: osoba je chráněná před hromadnými úpravami. */
    locked: "uzamčeno",
    /** Druhy jmen osoby. */
    namePrimary: "Jméno",
    nameBirth: "Rodné jméno",
    nameMarried: "Jméno po sňatku",
    nameNickname: "Přezdívka",
    removeName: "Odebrat jméno",
    /** Titul před jménem (Ing., MUDr.). */
    prefixTitle: "Titul",
    given: "Jméno",
    surname: "Příjmení",
    /** Titul za jménem (Ph.D., CSc.). */
    suffixTitle: "Titul za",
    addName: "+ Další jméno…",
    events: "Události",
    otherDetails: "Další údaje",
    nameCustom: "Pojmenovat vlastní údaj",
    removeDetail: "Odebrat údaj",
    addDetail: "+ Přidat údaj…",
    customNames: "Názvy vlastních údajů…",
    notes: "Poznámky",
    registry: "Matriky",
    registryPlaceholder: "Odkud údaje pocházejí (matrika, kniha, strana)…",
    eventKind: "Druh události",
    datePlaceholder: "Datum (např. 12.3.1890, okolo 1900)",
    removeEvent: "Odebrat událost",
    place: "Místo",
    /** Popis události podle druhu: u povolání název povolání, u vzdělání škola. */
    occupation: "Povolání",
    school: "Škola, obor",
    description: "Popis",
    addEvent: "+ Přidat událost…",
    otherEvent: "Jiná událost…",
    /** Okno úpravy svazku (manželství, partnerství). */
    union: "Svazek",
    unionKind: "Druh svazku",
    /** Záložky při přidávání příbuzného. */
    newPerson: "Nová osoba",
    existingPerson: "Osoba z rodokmenu",
  },

  /** Menší okna hlavní části programu. */
  dialogs: {
    /** Shrnutí osoby nebo svatby jako text. */
    copied: "Zkopírováno ✓",
    copy: "Kopírovat",
    saveFile: "Uložit…",
    print: "Tisknout…",
    /** Výchozí název souboru se shrnutím. */
    summaryFile: "shrnutí",
    textFilter: "Text",
    /** Údaje o rodokmenu (stránka O rodokmenu). */
    treeInfoTitle: "Údaje o rodokmenu",
    edit: "Upravit",
    infoName: "Název",
    infoNamePlaceholder: "např. Rodokmen rodu Novákových",
    infoAuthor: "Autor",
    /** Kdy byl rodokmen založen; volný text. */
    infoCreated: "Vytvořeno",
    infoCreatedPlaceholder: "např. 1998 nebo jaro 2004",
    /** Lidé, kteří s rodokmenem pomáhali. */
    infoCoworkers: "Spolupracovali",
    infoNote: "Další údaje",
    infoEmpty: "Zatím nevyplněno. Můžete doplnit název, autora a další údaje.",
    /** Historie změn. */
    historyTitle: "Historie změn",
    historyHint:
      "Všechny úpravy od otevření rodokmenu (až 500 kroků). Kliknutím na řádek se rodokmen vrátí do stavu po této úpravě. " +
      "Vrácené úpravy zůstanou v seznamu šedě, dokud neprovedete novou změnu, a jde je zase obnovit. Starší stavy najdete v zálohách.",
    historyStart: "Stav při otevření",
    /** Štítek u aktuálního stavu v historii. */
    historyNow: "teď",
    historyBack: (n: number) => `Rodokmen je vrácený o ${n} ${pluralCs(n, "krok", "kroky", "kroků")}`,
    historyForward: (n: number) => `Znovu provedeno ${n} ${pluralCs(n, "krok", "kroky", "kroků")}`,
    /** Zálohy. */
    damagedTitle: "Rodokmen je poškozený",
    backupsTitle: "Zálohy rodokmenu",
    damagedText: (file: string) =>
      `Soubor ${file} nejde bezpečně otevřít, je poškozený. Obnovte ho prosím ze zálohy. Poškozený soubor se neztratí, odloží se mezi zálohy.`,
    backupsHint:
      "Program zálohuje rodokmen při každém otevření a během práce každých 15 minut. Drží posledních 10 záloh a k tomu jednu zálohu z každého z posledních 30 dnů.",
    noBackups: "Pro tento rodokmen zatím žádné zálohy nejsou.",
    newest: "(nejnovější)",
    restore: "Obnovit",
    backupPassword: (date: string) => `Záloha z ${date} je chráněná heslem. Zadejte heslo, které rodokmen měl v době zálohy.`,
    wrongBackupPassword: "Heslo k záloze není správné.",
    restoreQuestion: (date: string) =>
      `Obnovit rodokmen do stavu z ${date}? Současný stav se předtím odloží mezi zálohy, takže se k němu můžete vrátit.`,
    openBackupsFolder: "Otevřít složku záloh",
    /** Výběr osoby ze seznamu. */
    goToCard: "Přejít na kartu osoby",
    noMatch: "Nikdo nevyhovuje.",
  },

  /** Názvy údajů z rodokmenu (stejné v oknech, výpisech i PDF). */
  labels: {
    /** Druhy událostí. */
    events: {
      birth: "Narození",
      baptism: "Křest",
      death: "Úmrtí",
      burial: "Pohřeb",
      marriage: "Sňatek",
      divorce: "Rozvod",
      residence: "Bydliště",
      occupation: "Povolání",
      education: "Vzdělání",
      // další události z GEDCOM
      cremation: "Kremace",
      adoption: "Adopce",
      bar_mitzvah: "Bar micva",
      bat_mitzvah: "Bat micva",
      blessing: "Požehnání",
      adult_christening: "Křest v dospělosti",
      /** Církevní svátost (biřmování), ne konfirmace v obecném smyslu. */
      confirmation: "Biřmování",
      first_communion: "První svaté přijímání",
      /** Kněžské svěcení. */
      ordination: "Svěcení",
      naturalization: "Udělení občanství",
      emigration: "Vystěhování",
      immigration: "Přistěhování",
      census: "Sčítání lidu",
      probate: "Dědické řízení",
      will: "Závěť",
      graduation: "Absolutorium",
      retirement: "Odchod do důchodu",
      military: "Vojenská služba",
      religion: "Vyznání",
      event: "Událost",
      engagement: "Zasnoubení",
      marriage_banns: "Ohlášky",
      marriage_contract: "Svatební smlouva",
      marriage_license: "Povolení k sňatku",
      marriage_settlement: "Předmanželská smlouva",
      annulment: "Prohlášení manželství za neplatné",
      divorce_filed: "Žádost o rozvod",
    } as Record<string, string>,
    /** Doplňující údaje k události; malým písmenem, píše se za název události. */
    details: {
      cause: "příčina",
      officiant: "oddávající",
      witnesses: "svědci",
      /** Kmotr nebo kmotra při křtu. */
      godparent: "kmotr",
      source: "pramen",
    } as Record<string, string>,
    attributes: {
      email: "E-mail",
      phone: "Telefon",
      web: "Web",
      religion: "Vyznání",
      nationality: "Národnost",
      citizenship: "Státní občanství",
    } as Record<string, string>,
    /** Vlastní údaj bez pojmenování; parametr je číslo 1–5. */
    customField: (n: string) => `Vlastní údaj ${n}`,
    /** Druh partnerského svazku. */
    unions: {
      partners: "Partneři",
      married: "Manželství",
      divorced: "Rozvedené manželství",
    } as Record<string, string>,
    /** Nadpis rodiny na kartě osoby podle vztahu dítěte k rodičům. U vlastních rodičů
     *  („birth“) se nadpis nezobrazuje, proto je prázdný. */
    relations: {
      birth: "",
      adopted: "Adoptivní rodina",
      step: "Nevlastní rodina",
      foster: "Pěstounská rodina",
    } as Record<string, string>,
  },

  /** Množné číslo „osoba“ (pro funkce, které ho potřebují). */
  people: (n: number) => `${n} ${pluralCs(n, "osoba", "osoby", "osob")}`,
};

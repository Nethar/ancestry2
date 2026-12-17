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

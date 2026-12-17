// Texty nápovědy a tipů (čeština je zdroj, ostatní jazyky viz CLAUDE.md, Překlady).
import { language, localized, type Lang } from "$lib/i18n";

export const tx = localized({
  cs: {
    helpMenu: "Nápověda (F1)",
    helpTitle: "Nápověda k programu na webu; klávesa F1 otevře nápovědu k právě otevřenému oknu",
    tipMenu: "Tip dne…",
    tipMenuTitle: "Užitečné rady k programu",
    tipTitle: "Tip dne",
    tipCounter: (n: number, total: number) => `Tip ${n} z ${total}`,
    showAtStart: "Zobrazovat tipy při spuštění",
    previous: "← Předchozí",
    next: "Další tip →",
    close: "Zavřít",
    moreHelp: "Celá nápověda",
  },
  de: {
    helpMenu: "Hilfe (F1)",
    helpTitle: "Hilfe zum Programm im Web; F1 öffnet die Hilfe zum gerade geöffneten Fenster",
    tipMenu: "Tipp des Tages…",
    tipMenuTitle: "Nützliche Hinweise zum Programm",
    tipTitle: "Tipp des Tages",
    tipCounter: (n, total) => `Tipp ${n} von ${total}`,
    showAtStart: "Tipps beim Start anzeigen",
    previous: "← Zurück",
    next: "Nächster Tipp →",
    close: "Schließen",
    moreHelp: "Ganze Hilfe",
  },
  fr: {
    helpMenu: "Aide (F1)",
    helpTitle: "Aide du programme sur le web ; la touche F1 ouvre l’aide de la fenêtre ouverte",
    tipMenu: "Astuce du jour…",
    tipMenuTitle: "Conseils utiles sur le programme",
    tipTitle: "Astuce du jour",
    tipCounter: (n, total) => `Astuce ${n} sur ${total}`,
    showAtStart: "Afficher les astuces au démarrage",
    previous: "← Précédente",
    next: "Astuce suivante →",
    close: "Fermer",
    moreHelp: "Toute l’aide",
  },
});

/** Tipy dne: krátké rady k věcem, které nejsou na první pohled vidět. */
const tipsCs: string[] = [
  "Klávesa F1 otevře nápovědu k oknu, se kterým právě pracujete.",
  "Rodokmen ve formátu Ancestry 2 se ukládá sám: každá změna se hned zapíše. Značka ✓ Uloženo v liště to potvrzuje.",
  "Každou úpravu vrátíte tlačítkem ↶ nebo zkratkou Ctrl Z (na Macu ⌘ Z), i smazání osoby. Celý seznam kroků ukáže tlačítko Historie.",
  "Program rodokmen průběžně zálohuje. Zálohy najdete v panelu O rodokmenu a z kterékoli se dá rodokmen obnovit.",
  "Při hledání osoby nezáleží na diakritice: „dolezal“ najde i Doležala. Do hledání skočíte zkratkou Ctrl F (⌘ F).",
  "Klávesami Alt ← a Alt → se vracíte po osobách, které jste prošli, jako v prohlížeči.",
  "Datum můžete zapsat i přibližně: „okolo 1890“, „před 1890“, „mezi 1880 a 1890“ nebo jen „3.1890“.",
  "Při psaní místa program nabízí místa, která už v rodokmenu jsou, takže se stejné místo nepíše pokaždé jinak.",
  "Přidáte-li dítě nebo manželku, příjmení se předvyplní podle rodiny (Novák → Nováková).",
  "Formulář osoby upozorní na data, která nedávají smysl, třeba úmrtí před narozením nebo matku mladší než dítě.",
  "Rodokmeny z Ancestry 1 (.rodz, .rodx, .rod) otevřete přímo. Převedou se v paměti a původní soubor zůstane beze změny.",
  "Rodokmen můžete chránit heslem (Nástroje → Heslo k rodokmenu). Zašifruje se celý i se zálohami. Zapomenuté heslo ale nejde obnovit.",
  "Dvojklikem na soubor rodokmenu v průzkumníku nebo ve Finderu se otevře v už spuštěném programu.",
  "Fotky a dokumenty stačí přetáhnout myší do okna programu a připojí se k vybrané osobě.",
  "Strom předků, potomků i příbuzenstva se dá posouvat myší, přibližovat kolečkem a vytisknout nebo uložit jako PDF.",
  "Uložené zobrazení si pamatuje rozložení stromu: boxy můžete přesouvat, doplnit čáry a komentáře.",
  "Okno Příbuzní a vztahy najde, jak jsou spřízněné libovolné dvě osoby.",
  "Export → Webové stránky vytvoří stránky rodokmenu, které fungují i bez internetu. Žijícím osobám skryje údaje podle zvolené ochrany soukromí.",
  "Export → Tabulka uloží osoby do Excelu nebo CSV a sloupce si vyberete sami.",
  "GEDCOM je společný formát programů pro rodokmeny. Ancestry 2 ho umí načíst i uložit (verze 5.5.1 i 7.0).",
];

/** Tipps des Tages (Deutsch), gleiche Reihenfolge wie tipsCs. */
const tipsDe: string[] = [
  "Die Taste F1 öffnet die Hilfe zu dem Fenster, in dem Sie gerade arbeiten.",
  "Ein Stammbaum im Format von Ancestry 2 speichert sich selbst: Jede Änderung wird sofort geschrieben. Das Zeichen ✓ Gespeichert in der Leiste bestätigt es.",
  "Jede Änderung nehmen Sie mit ↶ oder Strg Z (auf dem Mac ⌘ Z) zurück, auch das Löschen einer Person. Die ganze Liste der Schritte zeigt die Schaltfläche Verlauf.",
  "Das Programm sichert den Stammbaum laufend. Die Sicherungen finden Sie unter „Über den Stammbaum“, und aus jeder lässt sich der Stammbaum wiederherstellen.",
  "Bei der Personensuche spielen Umlaute und Akzente keine Rolle: „muller“ findet auch Müller. Zur Suche springen Sie mit Strg F (⌘ F).",
  "Mit Alt ← und Alt → gehen Sie wie im Browser durch die zuletzt angesehenen Personen.",
  "Ein Datum dürfen Sie auch ungefähr eingeben: „um 1890“, „vor 1890“, „zwischen 1880 und 1890“ oder nur „3.1890“.",
  "Beim Eintippen eines Ortes schlägt das Programm Orte vor, die schon im Stammbaum stehen, damit derselbe Ort nicht jedes Mal anders geschrieben wird.",
  "Fügen Sie ein Kind oder eine Ehefrau hinzu, wird der Nachname aus der Familie vorgeschlagen. Die Regeln dafür finden Sie in den Einstellungen.",
  "Das Personenformular weist auf unsinnige Daten hin, etwa einen Tod vor der Geburt oder eine Mutter, die jünger ist als ihr Kind.",
  "Stammbäume aus Ancestry 1 (.rodz, .rodx, .rod) öffnen Sie direkt. Sie werden im Speicher umgewandelt, die ursprüngliche Datei bleibt unverändert.",
  "Den Stammbaum können Sie mit einem Passwort schützen (Extras → Passwort für den Stammbaum). Er wird samt Sicherungen verschlüsselt. Ein vergessenes Passwort lässt sich aber nicht wiederherstellen.",
  "Ein Doppelklick auf eine Stammbaumdatei im Explorer oder Finder öffnet sie im bereits laufenden Programm.",
  "Fotos und Dokumente ziehen Sie einfach mit der Maus ins Programmfenster, sie werden der gewählten Person zugeordnet.",
  "Ahnentafel, Nachfahrentafel und Verwandtschaftstafel lassen sich mit der Maus verschieben, mit dem Mausrad vergrößern und drucken oder als PDF speichern.",
  "Eine gespeicherte Ansicht merkt sich die Anordnung des Baums: Sie können Kästchen verschieben und Linien und Kommentare ergänzen.",
  "Das Fenster „Verwandte und Beziehungen“ findet heraus, wie zwei beliebige Personen miteinander verwandt sind.",
  "Export → Webseiten erstellt Seiten des Stammbaums, die auch ohne Internet funktionieren. Bei lebenden Personen blendet es Angaben nach dem gewählten Datenschutz aus.",
  "Export → Tabelle speichert die Personen für Excel oder als CSV, die Spalten wählen Sie selbst.",
  "GEDCOM ist das gemeinsame Format der Genealogieprogramme. Ancestry 2 kann es lesen und schreiben (Version 5.5.1 und 7.0).",
];

/** Astuces du jour (français), même ordre que tipsCs. */
const tipsFr: string[] = [
  "La touche F1 ouvre l’aide de la fenêtre dans laquelle vous travaillez.",
  "Un arbre au format Ancestry 2 s’enregistre tout seul : chaque modification est écrite aussitôt. La mention ✓ Enregistré dans la barre le confirme.",
  "Toute modification s’annule avec ↶ ou Ctrl Z (⌘ Z sur Mac), même la suppression d’une personne. Le bouton Historique affiche la liste complète des étapes.",
  "Le programme sauvegarde l’arbre régulièrement. Les sauvegardes se trouvent dans « À propos de l’arbre » et chacune permet de restaurer l’arbre.",
  "La recherche ignore les accents : « helene » trouve aussi Hélène. Ctrl F (⌘ F) place le curseur dans la recherche.",
  "Alt ← et Alt → permettent de revenir sur les personnes déjà consultées, comme dans un navigateur.",
  "Une date peut être approximative : « vers 1890 », « avant 1890 », « entre 1880 et 1890 » ou simplement « 3.1890 ».",
  "Quand vous saisissez un lieu, le programme propose les lieux déjà présents dans l’arbre, pour qu’un même lieu ne soit pas écrit de plusieurs façons.",
  "Quand vous ajoutez un enfant ou une épouse, le nom de famille est proposé d’après la famille. Les règles se trouvent dans les Préférences.",
  "Le formulaire de la personne signale les dates incohérentes, par exemple un décès avant la naissance ou une mère plus jeune que son enfant.",
  "Les arbres d’Ancestry 1 (.rodz, .rodx, .rod) s’ouvrent directement. Ils sont convertis en mémoire et le fichier d’origine reste inchangé.",
  "Vous pouvez protéger l’arbre par un mot de passe (Outils → Mot de passe de l’arbre). Il est entièrement chiffré, sauvegardes comprises. Un mot de passe oublié ne peut cependant pas être récupéré.",
  "Un double-clic sur un fichier d’arbre dans l’Explorateur ou le Finder l’ouvre dans le programme déjà lancé.",
  "Il suffit de faire glisser photos et documents dans la fenêtre du programme pour les associer à la personne choisie.",
  "Les arbres d’ascendance, de descendance et de parenté se déplacent à la souris, s’agrandissent avec la molette et s’impriment ou s’enregistrent en PDF.",
  "Une vue enregistrée mémorise la disposition de l’arbre : vous pouvez déplacer les cases, ajouter des traits et des commentaires.",
  "La fenêtre « Parenté et liens » trouve comment deux personnes quelconques sont apparentées.",
  "Exporter → Site web crée des pages de l’arbre qui fonctionnent aussi sans Internet. Les informations des personnes vivantes sont masquées selon la protection choisie.",
  "Exporter → Tableau enregistre les personnes pour Excel ou en CSV, avec les colonnes de votre choix.",
  "GEDCOM est le format commun des logiciels de généalogie. Ancestry 2 sait le lire et l’écrire (versions 5.5.1 et 7.0).",
];

/**
 * Tipy dne v dalších jazycích: celý seznam (ve stejném pořadí jako čeština).
 * Jazyk bez seznamu ukáže tipy česky.
 */
const tipsByLang: Partial<Record<Lang, string[]>> = { de: tipsDe, fr: tipsFr };

/** Tipy dne v jazyce rozhraní. */
export function tips(): string[] {
  return tipsByLang[language()] ?? tipsCs;
}

/**
 * Kotvy stránky nápovědy podle titulku otevřeného okna (začátek titulku).
 * Nápověda na webu je česká a kotvy počítají s českými titulky oken.
 */
export const helpAnchors: [string, string][] = [
  ["Upravit osobu", "upravy"],
  ["Nová osoba", "upravy"],
  ["Svazek", "pribuzni"],
  ["Příbuzní a vztahy", "vztahy"],
  ["Historie změn", "zpet"],
  ["Zálohy rodokmenu", "zalohy"],
  ["Rodokmen je poškozený", "zalohy"],
  ["Heslo k rodokmenu", "heslo"],
  ["Nastavení", "nastaveni"],
  ["Tisk a export stromu", "tisk"],
  ["Import GEDCOM", "gedcom"],
  ["Export GEDCOM", "gedcom"],
  ["Webové stránky", "web"],
  ["Export tabulky", "tabulka"],
  ["Fotky a soubory", "fotky"],
  ["Vložit", "fotky"],
  ["Přiřadit osobě", "fotky"],
  ["Přidat osobu do zobrazení", "zobrazeni"],
  ["Aktualizace", "instalace"],
  ["Změna identifikátoru", "upravy"],
  ["Upravit komentář", "zobrazeni"],
  ["Nový komentář", "zobrazeni"],
  ["Formuláře osob", "tisk"],
  ["Hledat", "prehledy"],
  ["Hromadné mazání", "prehledy"],
  ["Nový rodokmen z vybraných osob", "prehledy"],
  ["Skupiny", "prehledy"],
  ["Seznam osob", "prehledy"],
  ["Statistika", "prehledy"],
  ["Výročí", "prehledy"],
  ["Kalkulačka dat", "datum"],
  ["Spojit s", "prehledy"],
  ["Shodná osoba", "prehledy"],
  ["Kontrola rodokmenu", "kontrola"],
  ["Názvy vlastních údajů", "upravy"],
];

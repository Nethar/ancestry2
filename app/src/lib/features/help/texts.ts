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
  },  pl: {
    helpMenu: "Pomoc (F1)",
    helpTitle: "Pomoc do programu w internecie; klawisz F1 otwiera pomoc do bieżącego okna",
    tipMenu: "Porada dnia…",
    tipMenuTitle: "Przydatne wskazówki do programu",
    tipTitle: "Porada dnia",
    tipCounter: (n, total) => `Porada ${n} z ${total}`,
    showAtStart: "Pokazuj porady przy uruchomieniu",
    previous: "← Poprzednia",
    next: "Następna porada →",
    close: "Zamknij",
    moreHelp: "Pełna pomoc",
  },
  pt: {
    helpMenu: "Ajuda (F1)",
    helpTitle: "Ajuda do programa na Internet; a tecla F1 abre a ajuda da janela atual",
    tipMenu: "Dica do dia…",
    tipMenuTitle: "Conselhos úteis sobre o programa",
    tipTitle: "Dica do dia",
    tipCounter: (n, total) => `Dica ${n} de ${total}`,
    showAtStart: "Mostrar dicas ao iniciar",
    previous: "← Anterior",
    next: "Dica seguinte →",
    close: "Fechar",
    moreHelp: "Ajuda completa",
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

/** Porady dnia po polsku (ta sama kolejność co po czesku). */
const tipsPl: string[] = [
  "Klawisz F1 otwiera pomoc do okna, w którym właśnie pracujesz.",
  "Drzewo w formacie Ancestry 2 zapisuje się samo: każda zmiana jest od razu zapisywana. Potwierdza to znak ✓ Zapisano na pasku.",
  "Każdą zmianę cofniesz przyciskiem ↶ lub skrótem Ctrl Z (na Macu ⌘ Z), nawet usunięcie osoby. Pełną listę kroków pokazuje przycisk Historia.",
  "Program na bieżąco tworzy kopie zapasowe drzewa. Znajdziesz je w panelu O drzewie i z każdej można drzewo przywrócić.",
  "Przy wyszukiwaniu osoby polskie znaki nie mają znaczenia: „wojcik” znajdzie też Wójcika. Do wyszukiwania przejdziesz skrótem Ctrl F (⌘ F).",
  "Klawiszami Alt ← i Alt → wracasz do przeglądanych osób, jak w przeglądarce.",
  "Datę można wpisać także w przybliżeniu: „około 1890”, „przed 1890”, „między 1880 a 1890” albo tylko „3.1890”.",
  "Przy wpisywaniu miejsca program podpowiada miejsca, które już są w drzewie, więc ta sama miejscowość nie jest za każdym razem zapisana inaczej.",
  "Gdy dodasz dziecko lub żonę, nazwisko zostanie podpowiedziane według rodziny; zasady ustawisz w Ustawieniach.",
  "Formularz osoby ostrzega przed datami bez sensu, np. zgonem przed urodzeniem albo matką młodszą od dziecka.",
  "Drzewa z Ancestry 1 (.rodz, .rodx, .rod) otworzysz bezpośrednio. Zostaną przekonwertowane w pamięci, a oryginalny plik pozostanie bez zmian.",
  "Drzewo można chronić hasłem (Narzędzia → Hasło do drzewa). Zostanie zaszyfrowane w całości razem z kopiami. Zapomnianego hasła nie da się jednak odzyskać.",
  "Dwuklik na pliku drzewa w Eksploratorze lub Finderze otwiera go w już uruchomionym programie.",
  "Zdjęcia i dokumenty wystarczy przeciągnąć myszą do okna programu, a zostaną dołączone do zaznaczonej osoby.",
  "Drzewo przodków, potomków i krewnych można przesuwać myszą, przybliżać kółkiem oraz wydrukować lub zapisać jako PDF.",
  "Zapisany widok pamięta układ drzewa: ramki można przesuwać, dodawać linie i komentarze.",
  "Okno Krewni i pokrewieństwo znajdzie, jak spokrewnione są dowolne dwie osoby.",
  "Eksport → Strona internetowa tworzy strony drzewa działające także bez internetu. Dane osób żyjących ukrywa zgodnie z wybraną ochroną prywatności.",
  "Eksport → Tabela zapisuje osoby do Excela lub CSV, a kolumny wybierasz sam.",
  "GEDCOM to wspólny format programów genealogicznych. Ancestry 2 potrafi go wczytać i zapisać (wersje 5.5.1 i 7.0).",
];

/** Dicas do dia em português europeu (mesma ordem que em checo). */
const tipsPt: string[] = [
  "A tecla F1 abre a ajuda da janela com que está a trabalhar.",
  "Uma árvore no formato Ancestry 2 guarda-se sozinha: cada alteração é gravada de imediato. O sinal ✓ Guardado na barra confirma-o.",
  "Qualquer alteração pode ser anulada com o botão ↶ ou com Ctrl Z (no Mac ⌘ Z), até a eliminação de uma pessoa. O botão Histórico mostra a lista completa de passos.",
  "O programa faz cópias de segurança da árvore à medida que trabalha. Estão no painel Sobre a árvore e a árvore pode ser reposta a partir de qualquer uma.",
  "Ao procurar uma pessoa, os acentos não contam: «goncalves» encontra também Gonçalves. Vá para a pesquisa com Ctrl F (⌘ F).",
  "Com Alt ← e Alt → volta às pessoas que já consultou, como num navegador.",
  "A data pode ser aproximada: «cerca de 1890», «antes de 1890», «entre 1880 e 1890» ou só «3.1890».",
  "Ao escrever um local, o programa sugere os locais que já existem na árvore, para que o mesmo local não seja escrito de formas diferentes.",
  "Ao adicionar um filho ou cônjuge, o apelido é sugerido conforme a família; as regras ajustam-se nas Definições.",
  "A ficha da pessoa avisa de datas sem sentido, como o óbito antes do nascimento ou uma mãe mais nova do que o filho.",
  "As árvores do Ancestry 1 (.rodz, .rodx, .rod) abrem-se diretamente. São convertidas em memória e o ficheiro original fica inalterado.",
  "Pode proteger a árvore com palavra-passe (Ferramentas → Palavra-passe da árvore). Fica toda cifrada, incluindo as cópias. Mas uma palavra-passe esquecida não pode ser recuperada.",
  "Um duplo clique num ficheiro de árvore no Explorador ou no Finder abre-o no programa já em execução.",
  "Basta arrastar fotografias e documentos para a janela do programa para os associar à pessoa selecionada.",
  "As árvores de ascendentes, descendentes e parentes podem ser deslocadas com o rato, ampliadas com a roda e impressas ou guardadas em PDF.",
  "Uma vista guardada memoriza a disposição da árvore: pode mover as caixas e acrescentar linhas e comentários.",
  "A janela Parentes e parentesco descobre como estão aparentadas quaisquer duas pessoas.",
  "Exportar → Páginas web cria páginas da árvore que funcionam também sem Internet. Oculta os dados das pessoas vivas conforme a proteção de privacidade escolhida.",
  "Exportar → Tabela guarda as pessoas em Excel ou CSV, com as colunas que escolher.",
  "O GEDCOM é o formato comum dos programas de genealogia. O Ancestry 2 sabe importá-lo e exportá-lo (versões 5.5.1 e 7.0).",
];

/**
 * Tipy dne v dalších jazycích: celý seznam (ve stejném pořadí jako čeština).
 * Jazyk bez seznamu ukáže tipy česky.
 */
const tipsByLang: Partial<Record<Lang, string[]>> = { pl: tipsPl, pt: tipsPt };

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

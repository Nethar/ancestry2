// Texty ruční kontroly aktualizací.
import { localized } from "$lib/i18n";

export const tx = localized({
  cs: {
    menu: "Zkontrolovat aktualizace…",
    menuTitle: "Zjistit, zda je k dispozici nová verze",
    title: "Aktualizace",
    installed: (v: string) => `Nainstalovaná verze: ${v}`,
    checking: "Zjišťuji, zda je k dispozici nová verze…",
    latest: "Máte nejnovější verzi.",
    /** Následuje číslo verze tučně. */
    available: "K dispozici je nová verze",
    installHint: "Program si ji stáhne, nainstaluje a znovu se spustí. Otevřený rodokmen zůstane uložený.",
    failed: "Novou verzi se nepodařilo zjistit. Zkontrolujte připojení k internetu a zkuste to znovu.",
    later: "Později",
    update: "Aktualizovat",
  },
  pl: {
    menu: "Sprawdź aktualizacje…",
    menuTitle: "Sprawdź, czy jest dostępna nowa wersja",
    title: "Aktualizacja",
    installed: (v) => `Zainstalowana wersja: ${v}`,
    checking: "Sprawdzam, czy jest dostępna nowa wersja…",
    latest: "Masz najnowszą wersję.",
    available: "Dostępna jest nowa wersja",
    installHint: "Program ją pobierze, zainstaluje i uruchomi się ponownie. Otwarte drzewo pozostanie zapisane.",
    failed: "Nie udało się sprawdzić nowej wersji. Sprawdź połączenie z internetem i spróbuj ponownie.",
    later: "Później",
    update: "Zaktualizuj",
  },
  pt: {
    menu: "Procurar atualizações…",
    menuTitle: "Verificar se há uma nova versão disponível",
    title: "Atualização",
    installed: (v) => `Versão instalada: ${v}`,
    checking: "A verificar se há uma nova versão…",
    latest: "Tem a versão mais recente.",
    available: "Está disponível uma nova versão",
    installHint: "O programa transfere-a, instala-a e reinicia. A árvore aberta fica guardada.",
    failed: "Não foi possível verificar se há uma nova versão. Verifique a ligação à Internet e tente novamente.",
    later: "Mais tarde",
    update: "Atualizar",
  },
});

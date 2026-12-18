; Háčky instalátoru NSIS (tauri.conf.json → bundle.windows.nsis.installerHooks).

; Program se dřív jmenoval „Ancestry 2“ a instaloval se do složky podle tohoto názvu.
; Instalace nebo aktualizace na Atavia 2 starou instalaci nejdřív tiše odinstaluje
; (soubory, zástupce, záznam v Programech a funkcích), aby v počítači nezůstaly dvě kopie.
; Nastavení, naposledy otevřené rodokmeny ani rodokmeny samotné se tím nemažou:
; nastavení patří identifikátoru programu, který zůstává stejný, a odinstalace
; bez /DELETEAPPDATA data programu nechá.
; Běží před zápisem přípon souborů, takže přípony pak zaregistruje už nová instalace.
!macro NSIS_HOOK_PREINSTALL
  ReadRegStr $R1 HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\Ancestry 2" "InstallLocation"
  ${If} $R1 != ""
    ; cesta je uložená v uvozovkách
    StrCpy $R2 $R1 1
    ${If} $R2 == '"'
      StrCpy $R1 $R1 -1 1
    ${EndIf}
    ${If} $R1 != $INSTDIR
    ${AndIf} ${FileExists} "$R1\uninstall.exe"
      ExecWait '"$R1\uninstall.exe" /S _?=$R1'
      Delete "$R1\uninstall.exe"
      RMDir "$R1"
    ${EndIf}
  ${EndIf}
!macroend

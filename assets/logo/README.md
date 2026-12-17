# Logo a ikony Ancestry 2

Písmeno A složené z rodokmenu: tři osoby (uzly) spojené čarami, příčka je partnerský vztah.

| Soubor | Použití |
| --- | --- |
| `icon.svg` | plná kresba: ikony aplikace od 48 px výš, logo v hlavičce webu a aplikace (`site/logo.svg`, `app/static/logo.svg`) |
| `icon-small.svg` | zjednodušená kresba pro 16–32 px fyzických pixelů: favicona webu i aplikace, malé ikony v .ico |
| `icon-macos.svg` | plná kresba s okrajem podle mřížky macOS (`icon.icns`) |

Barvy: pozadí `#2f6fde` (přechod `#3b7cf0` → `#2355c2`), osoby `#ffffff`, `#a9c8ff`, `#ff9cc4`.

Všechny ikony se generují skriptem `generate.sh` (potřebuje `npm ci` v `app/` a ImageMagick):
ikony aplikace pro Windows (`icon.ico`, i pro instalátor a odinstalátor), macOS (`icon.icns`)
a Linux (PNG), obrázky průvodce instalací (`icons/nsis/header.bmp`, `sidebar.bmp`), kopie SVG
v `site/` a `app/static/`, `site/favicon.ico` a `site/apple-touch-icon.png`.

Skript nakonec zapíše otisky zdrojů i výsledků do `icons.sha256`. CI
(`.github/scripts/icons.mjs`) ověří, že se soubory s otisky shodují, že instalátor
používá naše ikony a že nikde nezůstala výchozí ikona Tauri. Po změně SVG tedy vždy
spusťte `generate.sh` a výsledek commitněte celý.

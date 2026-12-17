# Logo a ikony Ancestry 2

Písmeno A složené z rodokmenu: tři osoby (uzly) spojené čarami, příčka je partnerský vztah.

| Soubor | Použití |
| --- | --- |
| `icon.svg` | plná kresba, ikony aplikace od 48 px výš |
| `icon-small.svg` | zjednodušená kresba pro 16–32 px, favicona webu i aplikace, logo v hlavičce |
| `icon-macos.svg` | plná kresba s okrajem podle mřížky macOS (`icon.icns`) |

Barvy: pozadí `#2f6fde` (přechod `#3b7cf0` → `#2355c2`), osoby `#ffffff`, `#a9c8ff`, `#ff9cc4`.

Ikony aplikace pro Windows, macOS a Linux se generují skriptem `generate.sh`
(potřebuje `npm ci` v `app/` a ImageMagick). Kopie `icon-small.svg` jsou
v `site/favicon.svg` a `app/static/favicon.svg`; při změně je zkopírujte ručně
a vygenerujte i `site/favicon.ico` a `site/apple-touch-icon.png`.

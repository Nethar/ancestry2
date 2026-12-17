#!/usr/bin/env bash
# Vygeneruje ikony aplikace pro všechny platformy z SVG zdrojů v tomto adresáři.
# Potřebuje: nainstalované závislosti v app/ (npm ci) a ImageMagick (magick nebo convert).
# SVG vykresluje Tauri CLI, ImageMagick jen zmenšuje PNG a skládá .ico.
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
root="$(cd "$here/../.." && pwd)"
icons="$root/app/src-tauri/icons"
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT
im="$(command -v magick || command -v convert)"

cd "$root/app"
# Plná kresba: všechny PNG, .ico a .icns
npx tauri icon "$here/icon.svg" -o "$icons"
# macOS: ikona s okrajem podle mřížky Apple
npx tauri icon "$here/icon-macos.svg" -o "$tmp/macos"
cp "$tmp/macos/icon.icns" "$icons/icon.icns"
# Malé velikosti: zjednodušená kresba
npx tauri icon "$here/icon-small.svg" -o "$tmp/small"
cp "$tmp/small/32x32.png" "$icons/32x32.png"
# Windows .ico: 16–32 px ze zjednodušené kresby, 48 px a víc z plné
for s in 16 24; do "$im" "$tmp/small/64x64.png" -resize ${s}x${s} "$tmp/s$s.png"; done
cp "$tmp/small/32x32.png" "$tmp/s32.png"
for s in 48 64 128 256; do "$im" "$icons/icon.png" -resize ${s}x${s} "$tmp/f$s.png"; done
"$im" "$tmp"/s16.png "$tmp"/s24.png "$tmp"/s32.png "$tmp"/f48.png "$tmp"/f64.png "$tmp"/f128.png "$tmp"/f256.png "$icons/icon.ico"
# Mobilní ikony nepoužíváme
rm -rf "$icons/android" "$icons/ios" "$icons/64x64.png"

# Instalátor Windows (NSIS): ikona instalátoru a odinstalátoru je icon.ico (tauri.conf.json),
# obrázky průvodce musí být 24bitové BMP: záhlaví 150×57 a boční pruh 164×314.
mkdir -p "$icons/nsis"
"$im" -size 150x57 xc:white \( "$icons/icon.png" -resize 45x45 \) -gravity east -geometry +8+0 -composite \
  -type TrueColor "BMP3:$icons/nsis/header.bmp"
"$im" -size 164x314 gradient:'#f4f7fd'-'#dbe6fa' \( "$icons/icon.png" -resize 112x112 \) -gravity north -geometry +0+56 -composite \
  -type TrueColor "BMP3:$icons/nsis/sidebar.bmp"

# Web a aplikace: kopie SVG, favicona a ikona pro iOS
cp "$here/icon.svg" "$root/site/logo.svg"
cp "$here/icon.svg" "$root/app/static/logo.svg"
cp "$here/icon-small.svg" "$root/site/favicon.svg"
cp "$here/icon-small.svg" "$root/app/static/favicon.svg"
"$im" "$tmp/s16.png" "$tmp/s32.png" "$root/site/favicon.ico"
"$im" "$icons/icon.png" -resize 180x180 -strip -define png:exclude-chunks=date,time "$root/site/apple-touch-icon.png"

# Otisky zdrojů a výsledků: CI (.github/scripts/icons.mjs) z nich pozná, že ikony
# odpovídají zdrojům a nikde nezůstala stará ikona.
node "$root/.github/scripts/icons.mjs" --write
echo "Ikony vygenerovány do $icons"

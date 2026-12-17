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
echo "Ikony vygenerovány do $icons"

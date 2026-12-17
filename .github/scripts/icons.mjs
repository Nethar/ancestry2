// Ikony programu musí všude odpovídat zdrojům v assets/logo (generate.sh).
// node .github/scripts/icons.mjs           ověří otisky, nastavení instalátoru a že nikde
//                                          nezůstala výchozí ikona Tauri
// node .github/scripts/icons.mjs --write   zapíše otisky (volá generate.sh)
import { createHash } from "node:crypto";
import { existsSync, readdirSync, readFileSync, writeFileSync } from "node:fs";

const root = new URL("../../", import.meta.url);
const at = (p) => new URL(p, root);
const MANIFEST = "assets/logo/icons.sha256";

/** Zdroje a všechny soubory, které se z nich generují. */
function tracked() {
  const icons = (dir) =>
    readdirSync(at(dir), { withFileTypes: true })
      .filter((e) => e.isFile())
      .map((e) => `${dir}/${e.name}`);
  return [
    "assets/logo/icon.svg",
    "assets/logo/icon-small.svg",
    "assets/logo/icon-macos.svg",
    ...icons("app/src-tauri/icons"),
    ...icons("app/src-tauri/icons/nsis"),
    "site/logo.svg",
    "site/favicon.svg",
    "site/favicon.ico",
    "site/apple-touch-icon.png",
    "app/static/logo.svg",
    "app/static/favicon.svg",
  ].sort();
}

const sha = (p) => createHash("sha256").update(readFileSync(at(p))).digest("hex");

if (process.argv.includes("--write")) {
  writeFileSync(at(MANIFEST), tracked().map((p) => `${sha(p)}  ${p}`).join("\n") + "\n");
  console.log(`Otisky ikon zapsány do ${MANIFEST}`);
  process.exit(0);
}

const errors = [];

// 1) Výsledky odpovídají zdrojům: otisky se shodují s posledním během generate.sh.
const manifest = new Map(
  readFileSync(at(MANIFEST), "utf8")
    .trim()
    .split("\n")
    .map((l) => l.split(/\s+/))
    .map(([h, p]) => [p, h]),
);
for (const p of tracked()) {
  if (!manifest.has(p)) errors.push(`${p}: chybí v ${MANIFEST} (spusťte assets/logo/generate.sh)`);
  else if (manifest.get(p) !== sha(p)) errors.push(`${p}: neodpovídá zdrojům (spusťte assets/logo/generate.sh)`);
}
for (const p of manifest.keys()) if (!existsSync(at(p))) errors.push(`${p}: soubor chybí`);

// 2) Žádná výchozí ikona Tauri (kolečka) ze základní kostry projektu.
const DEFAULT_TAURI = new Set([
  "1f3689f6374b0553", "3dc10493b7de48a6", "5412fce324344999", "624dd93ddb1f0d69",
  "66a6b51da8962a94", "69194785eef43239", "80d93a5257c89ea5", "b5d93c8ec365c08b",
  "c348fcf2d2f2f971", "c3ce70e22ec2ed3e", "d151f11e325f7502", "d46dc2bc568f911b",
  "e38ca88e1d5490f3", "f9eca6f00dba41cf", "fd8658ff0e2c177c", "fe8da53273722bb6",
]);
for (const p of tracked()) if (DEFAULT_TAURI.has(sha(p).slice(0, 16))) errors.push(`${p}: výchozí ikona Tauri`);

// 3) Instalátor Windows používá naše ikony a obrázky (jinak NSIS dá své výchozí).
const tauri = JSON.parse(readFileSync(at("app/src-tauri/tauri.conf.json"), "utf8"));
const icon = tauri.bundle?.icon ?? [];
if (!icon.includes("icons/icon.ico") || !icon.includes("icons/icon.icns")) errors.push("tauri.conf.json: bundle.icon bez icon.ico nebo icon.icns");
const nsis = tauri.bundle?.windows?.nsis ?? {};
const want = {
  installerIcon: "icons/icon.ico",
  uninstallerIcon: "icons/icon.ico",
  headerImage: "icons/nsis/header.bmp",
  sidebarImage: "icons/nsis/sidebar.bmp",
};
for (const [key, file] of Object.entries(want)) {
  if (nsis[key] !== file) errors.push(`tauri.conf.json: bundle.windows.nsis.${key} má být "${file}"`);
}
// obrázky NSIS: 24bitové BMP správné velikosti
for (const [file, w, h] of [["header.bmp", 150, 57], ["sidebar.bmp", 164, 314]]) {
  const p = `app/src-tauri/icons/nsis/${file}`;
  if (!existsSync(at(p))) continue;
  const b = readFileSync(at(p));
  const ok = b.toString("latin1", 0, 2) === "BM" && b.readInt32LE(18) === w && Math.abs(b.readInt32LE(22)) === h && b.readUInt16LE(28) === 24;
  if (!ok) errors.push(`${p}: musí být 24bitové BMP ${w}×${h}`);
}

if (errors.length) {
  console.error("Ikony neodpovídají zdrojům:\n- " + errors.join("\n- "));
  process.exit(1);
}
console.log(`Ikony v pořádku (${tracked().length} souborů).`);

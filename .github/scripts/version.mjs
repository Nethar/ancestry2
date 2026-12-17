// Jedno číslo verze ve všech souborech (Cargo.toml, app/package.json, tauri.conf.json).
// node .github/scripts/version.mjs            vypíše verzi a ověří, že všude souhlasí
// node .github/scripts/version.mjs 2.0.0-alpha.2   nastaví novou verzi všude
import { readFileSync, writeFileSync } from "node:fs";

const root = new URL("../../", import.meta.url);
const files = {
  cargo: new URL("Cargo.toml", root),
  pkg: new URL("app/package.json", root),
  lock: new URL("app/package-lock.json", root),
  tauri: new URL("app/src-tauri/tauri.conf.json", root),
};
const cargoRe = /(\[workspace\.package\][^[]*?\nversion\s*=\s*")([^"]+)(")/;

function read() {
  const cargo = readFileSync(files.cargo, "utf8").match(cargoRe)?.[2];
  const pkg = JSON.parse(readFileSync(files.pkg, "utf8")).version;
  const lock = JSON.parse(readFileSync(files.lock, "utf8"));
  const tauri = JSON.parse(readFileSync(files.tauri, "utf8")).version;
  return { cargo, pkg, lock: lock.version, lockRoot: lock.packages?.[""]?.version, tauri };
}

const [next] = process.argv.slice(2);
if (next) {
  // Tauri (MSI) i updater chtějí semver; předběžná verze jen jako -alpha.N, -beta.N, -rc.N
  if (!/^\d+\.\d+\.\d+(-(alpha|beta|rc)\.\d+)?$/.test(next)) {
    console.error(`Neplatná verze ${next}; použijte např. 2.0.0-alpha.2 nebo 2.0.0`);
    process.exit(1);
  }
  writeFileSync(files.cargo, readFileSync(files.cargo, "utf8").replace(cargoRe, `$1${next}$3`));
  for (const f of [files.pkg, files.lock, files.tauri]) {
    const json = JSON.parse(readFileSync(f, "utf8"));
    json.version = next;
    if (json.packages?.[""]) json.packages[""].version = next;
    writeFileSync(f, JSON.stringify(json, null, 2) + "\n");
  }
  console.log(`Verze nastavena na ${next}. Spusťte ještě cargo check, aby se aktualizoval Cargo.lock.`);
}

const v = read();
const values = new Set(Object.values(v));
if (values.size !== 1) {
  console.error("Čísla verzí se liší:", v);
  process.exit(1);
}
console.log(v.cargo);

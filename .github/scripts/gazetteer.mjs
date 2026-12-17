// Sestaví seznam obcí a jejich částí (Česko, Slovensko) se souřadnicemi z dat GeoNames
// (https://www.geonames.org, licence CC BY 4.0) pro hledání souřadnic bez internetu.
// Použití: node gazetteer.mjs <adresář s CZ.txt, SK.txt, admin1CodesASCII.txt, admin2Codes.txt> <výstup.tsv>
// Výstup: řádky „název \t šířka \t délka \t druh \t okres \t kraj \t stát \t obyvatel \t další názvy (|)“.
import { readFileSync, writeFileSync } from "node:fs";
import path from "node:path";

const [dir, out] = process.argv.slice(2);
const lines = (f) => readFileSync(path.join(dir, f), "utf8").split("\n").filter(Boolean).map((l) => l.split("\t"));

const admin1 = new Map(lines("admin1CodesASCII.txt").map((r) => [r[0], r[1]]));
const admin2 = new Map(lines("admin2Codes.txt").map((r) => [r[0], r[1]]));

/** Druh místa podle kódu GeoNames (kódy druhů z ancestry_core::places::PLACE_KINDS). */
function kind(cls, code) {
  if (cls === "A") return code === "ADM1" ? "region" : code === "ADM2" ? "district" : null;
  if (cls !== "P") return null;
  if (code === "PPLX") return "part";
  if (code === "PPLC" || code.startsWith("PPLA")) return "town";
  return "village";
}

const rows = [];
for (const country of ["CZ", "SK"]) {
  for (const r of lines(`${country}.txt`)) {
    const k = kind(r[6], r[7]);
    if (!k) continue;
    const name = r[1].trim();
    const population = Number(r[14]) || 0;
    // další názvy: jen latinkou, bez čísel a kódů, u velkých měst nejvýš deset
    let alt = [...new Set(r[3].split(",").map((s) => s.trim()))].filter(
      (s) => s && s !== name && /^[\p{Script=Latin}\s.'’-]+$/u.test(s) && !/^[A-Z]{2,4}$/.test(s),
    );
    if (alt.length > 10) alt = alt.slice(0, 10);
    rows.push([
      name,
      Number(r[4]).toFixed(5),
      Number(r[5]).toFixed(5),
      k,
      k === "region" || k === "district" ? "" : (admin2.get(`${r[8]}.${r[10]}.${r[11]}`) ?? ""),
      k === "region" ? "" : (admin1.get(`${r[8]}.${r[10]}`) ?? ""),
      country,
      String(population),
      alt.join("|"),
    ]);
  }
}
rows.sort((a, b) => (a[0] < b[0] ? -1 : a[0] > b[0] ? 1 : Number(b[7]) - Number(a[7])));
writeFileSync(out, rows.map((r) => r.join("\t")).join("\n") + "\n");
console.log(`${rows.length} míst`);

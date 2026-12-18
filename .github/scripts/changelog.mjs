// Seznam změn na webu (site/zmeny.html).
// PR s novinkou pro uživatele přidá řádek <li>…</li> do skrytého oddílu „Připravuje se“
// (id="dalsi"). Po vydání testovací verze job finish v nightly.yml přesune řádky, které byly
// v sestaveném stavu main, pod číslo této verze. Verze, jejíž sestavení se nedokončilo,
// tak v seznamu není a její řádky dostane další vydaná verze.
// Použití: node changelog.mjs release <verze> <zmeny.html ze sestaveného stavu> [site/zmeny.html]
//          node changelog.mjs notes <zmeny.html ze sestaveného stavu>
//            vypíše řádky „Připravuje se“ jako poznámky k vydání („- věta“), pro okno aktualizace
import { readFileSync, writeFileSync } from "node:fs";
import { fileURLToPath } from "node:url";

const MONTHS = ["ledna", "února", "března", "dubna", "května", "června", "července", "srpna", "září", "října", "listopadu", "prosince"];
const PENDING = /(<section class="changes" id="dalsi"[^>]*>[\s\S]*?<ul class="tips">)([\s\S]*?)(\s*<\/ul>\s*<\/section>)/;

/** Řádky <li> čekající na vydání. */
export function pendingItems(html) {
  const m = html.match(PENDING);
  if (!m) throw new Error("V zmeny.html chybí oddíl id=\"dalsi\"");
  return m[2].match(/<li>[\s\S]*?<\/li>/g) ?? [];
}

/** Poznámky k vydání z řádků <li>: text bez značek, každý řádek „- věta“. */
export function notes(items) {
  const decode = (t) =>
    t.replace(/&nbsp;/g, " ").replace(/&lt;/g, "<").replace(/&gt;/g, ">").replace(/&quot;/g, '"').replace(/&amp;/g, "&");
  return items
    .map((li) => decode(li.replace(/<[^>]*>/g, "")).replace(/\s+/g, " ").trim())
    .filter(Boolean)
    .map((t) => `- ${t}`);
}

/** „18. prosince 2026“ podle času v Praze. */
export function czechDate(date) {
  const [y, mo, d] = new Intl.DateTimeFormat("en-CA", { timeZone: "Europe/Prague" }).format(date).split("-").map(Number);
  return `${d}. ${MONTHS[mo - 1]} ${y}`;
}

/**
 * Přesune řádky `items` z oddílu „Připravuje se“ pod novou verzi (nad dosavadní nejnovější).
 * Řádky přidané do main až po sestavení zůstanou čekat. Bez řádků vrátí html beze změny.
 */
export function release(html, version, items, date) {
  const m = html.match(PENDING);
  if (!m) throw new Error("V zmeny.html chybí oddíl id=\"dalsi\"");
  if (html.includes(`id="v${version}"`)) return html;
  let rest = m[2];
  const moved = [];
  for (const item of items) {
    if (!rest.includes(item)) continue;
    rest = rest.replace(item, "");
    moved.push(item);
  }
  if (!moved.length) return html;
  rest = rest.replace(/\n\s*\n/g, "\n").replace(/\s+$/, "");
  const section = [
    "",
    "",
    `    <section class="changes" id="v${version}">`,
    `      <h2>${version} <span class="date">${czechDate(date)}</span></h2>`,
    `      <ul class="tips">`,
    ...moved.map((li) => `        ${li}`),
    `      </ul>`,
    `    </section>`,
  ].join("\n");
  const start = m.index;
  const end = start + m[0].length;
  return html.slice(0, start) + m[1] + rest + m[3] + section + html.slice(end);
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  if (process.argv[2] === "notes") {
    const lines = notes(pendingItems(readFileSync(process.argv[3], "utf8")));
    console.log(lines.length ? lines.join("\n") : "- drobné opravy a vylepšení");
    process.exit(0);
  }
  const [cmd, version, built, file = fileURLToPath(new URL("../../site/zmeny.html", import.meta.url))] = process.argv.slice(2);
  if (cmd !== "release" || !version || !built) {
    console.error("Použití: node changelog.mjs release <verze> <zmeny.html ze sestaveného stavu> [site/zmeny.html]");
    process.exit(1);
  }
  const html = readFileSync(file, "utf8");
  const next = release(html, version, pendingItems(readFileSync(built, "utf8")), new Date());
  if (next === html) console.log(`Seznam změn: pro ${version} nic nového.`);
  else {
    writeFileSync(file, next);
    console.log(`Seznam změn: přidána verze ${version}.`);
  }
}

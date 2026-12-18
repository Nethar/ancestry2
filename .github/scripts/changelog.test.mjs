// node --test .github/scripts/changelog.test.mjs
import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { czechDate, notes, pendingItems, release } from "./changelog.mjs";

const page = (items) => `<main>
    <section class="changes" id="dalsi" hidden>
      <h2>Připravuje se</h2>
      <ul class="tips">
${items.map((i) => `        <li>${i}</li>`).join("\n")}
      </ul>
    </section>

    <section class="changes" id="v2.0.1">
      <h2>2.0.1</h2>
    </section>
  </main>`;

test("datum česky podle Prahy", () => {
  assert.equal(czechDate(new Date("2026-12-18T22:30:00Z")), "18. prosince 2026");
  assert.equal(czechDate(new Date("2026-12-31T23:30:00Z")), "1. ledna 2027");
});

test("vydání přesune jen řádky ze sestaveného stavu", () => {
  const built = page(["A"]);
  const now = page(["A", "B – přidáno po sestavení"]);
  const out = release(now, "2.0.2", pendingItems(built), new Date("2026-12-18T12:00:00Z"));
  assert.deepEqual(pendingItems(out), ["<li>B – přidáno po sestavení</li>"]);
  assert.match(out, /<section class="changes" id="v2\.0\.2">\s*<h2>2\.0\.2 <span class="date">18\. prosince 2026<\/span><\/h2>\s*<ul class="tips">\s*<li>A<\/li>/);
  // nová verze je nad dosavadní nejnovější
  assert.ok(out.indexOf('id="v2.0.2"') < out.indexOf('id="v2.0.1"'));
  // opakovaný běh nic nezmění
  assert.equal(release(out, "2.0.2", ["<li>B – přidáno po sestavení</li>"], new Date()), out);
});

test("bez novinek se nic nemění", () => {
  const html = page([]);
  assert.equal(release(html, "2.0.2", pendingItems(html), new Date()), html);
});

test("site/zmeny.html má oddíl pro další verzi", () => {
  const html = readFileSync(new URL("../../site/zmeny.html", import.meta.url), "utf8");
  assert.ok(Array.isArray(pendingItems(html)));
});

test("poznámky k vydání jen z řádků Připravuje se, bez značek", () => {
  const items = pendingItems(page(["Mapa má <b>posuvník</b> roku.", "Žijící osoba &amp; úmrtí."]));
  assert.deepEqual(notes(items), ["- Mapa má posuvník roku.", "- Žijící osoba & úmrtí."]);
  assert.deepEqual(notes([]), []);
});

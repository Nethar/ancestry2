// Lidé na fotkách: zakreslení rámečku obličeje, výběr osoby a zrušení označení.
// Systémový dialog pro výběr souboru nejde ovládat, cesta se podstrčí přes window.
import { test } from "node:test";
import { mkdtempSync, writeFileSync } from "node:fs";
import os from "node:os";
import path from "node:path";
import {
  assert,
  By,
  byText,
  click,
  containing,
  driver,
  el,
  gone,
  inModal,
  modal,
  newTreeWithPerson,
  useApp,
} from "./helpers.mjs";

useApp();

// Nejmenší platný obrázek PNG 1×1 (syntetická data); v okně se roztáhne.
const PNG = Buffer.from(
  "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mP8z8BQDwAEhQGAhKmMIQAAAABJRU5ErkJggg==",
  "base64",
);
const dir = mkdtempSync(path.join(os.tmpdir(), "atavia-e2e-faces-"));
const photo = path.join(dir, "rodina.png");
writeFileSync(photo, PNG);

const tagger = '[aria-modal][aria-label^="Lidé na fotce"]';

test("označení obličeje na fotce a jeho zrušení", async () => {
  await newTreeWithPerson();
  await driver.executeScript("window.__mediaPick = arguments[0]", [photo]);
  await click(byText("+ Vložit…", "button"));
  await modal();
  await (await inModal(By.xpath(".//button[normalize-space(.)='Vložit']"))).click();
  await gone(By.css("[aria-modal]"));
  await click(containing("rodina", "button"));
  await modal();
  await click(byText("Označit obličeje", "button"));
  const frame = await el(By.css(`${tagger} .frame`));
  await el(containing("nikdo není označený"));
  await driver.wait(
    async () => (await driver.executeScript("return arguments[0].getBoundingClientRect().height", frame)) > 50,
    5000,
    "obrázek se nezobrazil",
  );
  // tah myší od středu doprava dolů zakreslí rámeček
  await driver
    .actions()
    .move({ origin: frame, x: -20, y: -20 })
    .press()
    .move({ origin: frame, x: 10, y: 5 })
    .move({ origin: frame, x: 30, y: 30 })
    .release()
    .perform();
  await el(containing("Kdo to je?"));
  // jediná osoba přiřazená k fotce bez označení je předvybraná
  await click(By.css(`${tagger} .pick button.primary`));
  await el(By.css(`${tagger} .box[aria-label="Obličej: Jan Testovací"]`));
  const box = await el(By.css(`${tagger} .box`));
  const r = await driver.executeScript("const r = arguments[0].getBoundingClientRect(); return { width: r.width, height: r.height };", box);
  assert.ok(r.width > 20 && r.height > 20, `rámeček ${r.width}×${r.height}`);

  // zrušení označení křížkem, osobě fotka zůstane
  await click(By.css(`${tagger} button[aria-label="Zrušit označení"]`));
  await gone(By.css(`${tagger} .box`));
  await el(containing("bez označení"));
  await click(By.css(`${tagger} header button.close`));
  await gone(By.css(tagger));
});

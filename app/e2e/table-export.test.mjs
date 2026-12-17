// Export tabulky: nabídka Export → Tabulka, volba sloupců a náhled.
import { test } from "node:test";
import { assert, byText, click, el, gone, inModal, newTreeWithPerson, By, useApp } from "./helpers.mjs";

useApp();

test("Náhled tabulky a volba sloupců", async () => {
  await newTreeWithPerson();
  await click(byText("Export ▾", "button"));
  await click(byText("Tabulka (Excel, CSV)…", "button"));
  // náhled obsahuje osobu a výchozí sloupce
  await el(By.xpath("//td[normalize-space(.)='Testovací']"));
  await el(By.xpath("//th[normalize-space(.)='Povolání']"));
  await el(By.xpath("//td[normalize-space(.)='muž']"));

  // vypnutý sloupec z náhledu zmizí
  await (await inModal(By.xpath(".//label[normalize-space(.)='Povolání']/input"))).click();
  await gone(By.xpath("//th[normalize-space(.)='Povolání']"));

  // přidaný sloupec se objeví
  await (await inModal(By.xpath(".//label[normalize-space(.)='Žije']/input"))).click();
  await el(By.xpath("//th[normalize-space(.)='Žije']"));

  // CSV nabízí oddělovač
  const format = await inModal(By.xpath(".//label[contains(., 'Formát')]/select"));
  await format.sendKeys("CSV");
  await el(By.xpath("//label[contains(., 'Oddělovač')]"));

  const note = await (await el(By.css(".preview .note"))).getText();
  assert.match(note, /celkem 1 osoba/);

  await (await inModal(byText("Zrušit", "button"))).click();
  await gone(By.css("[aria-modal]"));
});
